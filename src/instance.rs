use crate::{field_usage, sysml_ident, FieldUsage};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields};

pub(super) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "SysmlInstance requires a struct",
        ));
    };
    let members = match &data.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .map(render_field)
            .collect::<syn::Result<Vec<_>>>()?,
        Fields::Unit => Vec::new(),
        Fields::Unnamed(_) => {
            return Err(syn::Error::new_spanned(
                input,
                "SysmlInstance requires named fields",
            ));
        }
    };

    let symbol = sysml_ident(name);
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let body = if members.is_empty() {
        quote!(let _ = (output, depth);)
    } else {
        quote! {
            use ::std::fmt::Write as _;
            let indent = "    ".repeat(depth);
            #(#members)*
        }
    };
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            /// Renders a named SysML v2 part usage from this value.
            pub fn sysml_instance(&self, name: &str) -> ::std::result::Result<String, String> {
                if name.is_empty() || name.chars().any(char::is_control) {
                    return Err("a SysML usage name must be nonempty and contain no control characters".into());
                }
                let name = name.replace('\\', "\\\\").replace('\'', "\\'");
                let mut output = format!("part '{}' : {} [1] {{\n", name, #symbol);
                self.__sysml_write_members(&mut output, 1)?;
                output.push_str("}\n");
                Ok(output)
            }

            #[doc(hidden)]
            pub fn __sysml_write_members(
                &self, output: &mut String, depth: usize,
            ) -> ::std::result::Result<(), String> {
                #body
                Ok(())
            }
        }
    })
}

fn render_field(field: &syn::Field) -> syn::Result<TokenStream> {
    let ident = field.ident.as_ref().expect("named fields have identifiers");
    let name = sysml_ident(ident);
    let raw_name = ident.to_string();
    let item_name = raw_name.strip_prefix("r#").unwrap_or(&raw_name);
    let usage = field_usage(field, true)?;
    let kind = usage.kind;
    let absent = quote! {
        writeln!(output, "{}{} :>> {} [0];", indent, #kind, #name)
            .expect("writing to a String is infallible");
    };

    if kind == "part" && usage.multiplicity == "[*]" {
        return Ok(quote! {
            writeln!(output, "{}part :>> {} [{}];", indent, #name, self.#ident.len())
                .expect("writing to a String is infallible");
            for (index, value) in self.#ident.iter().enumerate() {
                writeln!(output, "{}part '{}[{}]' [1] :> {} {{", indent, #item_name, index, #name)
                    .expect("writing to a String is infallible");
                value.__sysml_write_members(output, depth + 1)?;
                writeln!(output, "{}}}", indent).expect("writing to a String is infallible");
            }
        });
    }

    let literal = (kind != "part").then(|| render_literal(&usage, &name));
    if usage.multiplicity == "[*]" {
        return Ok(quote! {
            if self.#ident.is_empty() {
                #absent
            } else {
                let mut values = Vec::with_capacity(self.#ident.len());
                for value in &self.#ident {
                    values.push(#literal);
                }
                writeln!(output, "{}{} :>> {} [{}] = ({});",
                    indent, #kind, #name, values.len(), values.join(", "))
                    .expect("writing to a String is infallible");
            }
        });
    }

    let present = if kind == "part" {
        quote! {
            writeln!(output, "{}part :>> {} [1] {{", indent, #name)
                .expect("writing to a String is infallible");
            value.__sysml_write_members(output, depth + 1)?;
            writeln!(output, "{}}}", indent).expect("writing to a String is infallible");
        }
    } else {
        quote! {
            let literal = #literal;
            writeln!(output, "{}{} :>> {} [1] = {};", indent, #kind, #name, literal)
                .expect("writing to a String is infallible");
        }
    };
    Ok(if usage.multiplicity == "[0..1]" {
        quote! {
            if let Some(value) = &self.#ident {
                #present
            } else {
                #absent
            }
        }
    } else {
        quote! {
            {
                let value = &self.#ident;
                #present
            }
        }
    })
}

fn render_literal(usage: &FieldUsage, name: &str) -> TokenStream {
    if usage.kind == "ref part" {
        return quote! {{
            let value: &str = value.as_ref();
            if value.is_empty() || value.chars().any(char::is_control) {
                return Err(format!("{}: reference ID must be nonempty and contain no control characters", #name));
            }
            format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))
        }};
    }
    match usage.symbol.as_str() {
        "ScalarValues::String" => quote! {{
            let value: &str = value.as_ref();
            let mut literal = String::from("\"");
            for character in value.chars() {
                match character {
                    '"' => literal.push_str("\\\""),
                    '\\' => literal.push_str("\\\\"),
                    '\n' => literal.push_str("\\n"),
                    '\r' => literal.push_str("\\r"),
                    '\t' => literal.push_str("\\t"),
                    control if control.is_control() => {
                        return Err(format!("{}: unsupported control character in string", #name));
                    }
                    character => literal.push(character),
                }
            }
            literal.push('"');
            literal
        }},
        "ScalarValues::Boolean" => numeric_literal(name, quote!(bool)),
        "ScalarValues::Integer" => numeric_literal(name, quote!(i128)),
        "ScalarValues::Natural" => numeric_literal(name, quote!(u128)),
        "ScalarValues::Rational" => quote! {{
            let text = value.to_string();
            // Validate that the text is a finite decimal number without using f64
            // (which would lose precision). Check for NaN/inf/empty/letters.
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Err(format!("{}: expected a finite real value", #name));
            }
            let mut chars = trimmed.chars();
            // Optional sign
            let first = match chars.next() {
                Some('+' | '-') => chars.next(),
                Some(c) => Some(c),
                None => None,
            };
            // Must start with a digit or a dot followed by a digit
            let mut has_digit = false;
            let mut has_dot = false;
            let mut valid = match first {
                Some('0'..='9') => { has_digit = true; true }
                Some('.') => { has_dot = true; true }
                _ => false,
            };
            for ch in chars {
                if ch >= '0' && ch <= '9' {
                    has_digit = true;
                } else if ch == '.' {
                    if has_dot {
                        valid = false;
                        break;
                    }
                    has_dot = true;
                } else {
                    valid = false;
                    break;
                }
            }
            if !valid || !has_digit {
                return Err(format!("{}: expected a finite real value", #name));
            }
            text
        }},
        _ => {
            let declared_type = usage.symbol.clone();
            quote! {{
                let enum_value = value.sysml_enum_value();
                let declared = #declared_type;
                let declared_type_name = declared.rsplit("::").next().unwrap_or(declared);
                // The enum value is in the form "EnumName::VariantName".
                // Extract the enum name (the part before the last ::).
                let parts: Vec<&str> = enum_value.split("::").collect();
                let value_type_name = if parts.len() > 1 {
                    parts[0]
                } else {
                    enum_value
                };
                if declared_type_name != value_type_name {
                    return Err(format!("{}: declared type {} does not match enum value type {}", #name, declared, enum_value));
                }
                enum_value.to_owned()
            }}
        }
    }
}

fn numeric_literal(name: &str, ty: TokenStream) -> TokenStream {
    quote! {{
        value.to_string().parse::<#ty>()
            .map_err(|error| format!("{}: {}", #name, error))?
            .to_string()
    }}
}
