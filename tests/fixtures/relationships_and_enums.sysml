part def Node {
    attribute name : ScalarValues::String;
}

part def Graph :> Node {
    part root : Node;
    part children : Node[*];
    part fallback : Node[0..1];
    ref part favorite_id : Node[0..1];
}

enum def Effect {
    enum Allow;
    enum RequireConfirmation;
}

abstract part def Decision;
part def Decision_Allow :> Decision {
}
part def Decision_Deny :> Decision {
    attribute reason : ScalarValues::String;
}
part def Decision_Redirect :> Decision {
    attribute value_0 : ScalarValues::String;
    attribute value_1 : ScalarValues::Natural[0..1];
}
