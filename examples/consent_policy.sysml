enum def PolicyScope { individual_only, group_allowed }
enum def ConsentLevel { guardian_required, opt_in, other }
part def VersionView {
    attribute major : ScalarValues::Natural;
    attribute minor : ScalarValues::Natural;
    attribute patch : ScalarValues::Natural;
}

part def PolicyVersionView {
    part version : VersionView;
    attribute reviewed : ScalarValues::Boolean;
    attribute published : ScalarValues::String;
    attribute privacy_improving : ScalarValues::Boolean;
    attribute meaning : ScalarValues::String;
    attribute change_log : ScalarValues::String;
}

part def RegionView {
    attribute region : ScalarValues::String;
    attribute level : ScalarValues::String;
    attribute custom_level : ScalarValues::String[0..1];
    attribute notice : ScalarValues::String[0..1];
}

part def PolicyView {
    attribute scope : ScalarValues::String;
    attribute id : ScalarValues::String;
    attribute kind : ScalarValues::String;
    part versions : PolicyVersionView[*];
    part regions : RegionView[*];
}

part 'currentPolicy' : PolicyView [1] {
    attribute :>> scope [1] = individual_only;
    attribute :>> id [1] = "data-sharing";
    attribute :>> kind [1] = "privacy";
    part :>> versions [1];
    part 'versions[0]' [1] :> versions {
        part :>> version [1] {
            attribute :>> major [1] = 1;
            attribute :>> minor [1] = 0;
            attribute :>> patch [1] = 0;
        }
        attribute :>> reviewed [1] = true;
        attribute :>> published [1] = "2026-01-01";
        attribute :>> privacy_improving [1] = false;
        attribute :>> meaning [1] = "optional-sharing-v1";
        attribute :>> change_log [1] = "Initial policy";
    }
    part :>> regions [4];
    part 'regions[0]' [1] :> regions {
        attribute :>> region [1] = "AU";
        attribute :>> level [1] = guardian_required;
        attribute :>> custom_level [0];
        attribute :>> notice [1] = "Ask a parent.";
    }
    part 'regions[1]' [1] :> regions {
        attribute :>> region [1] = "EU";
        attribute :>> level [1] = guardian_required;
        attribute :>> custom_level [0];
        attribute :>> notice [0];
    }
    part 'regions[2]' [1] :> regions {
        attribute :>> region [1] = "US-CA";
        attribute :>> level [1] = opt_in;
        attribute :>> custom_level [0];
        attribute :>> notice [1] = "Enable \"optional\" sharing.";
    }
    part 'regions[3]' [1] :> regions {
        attribute :>> region [1] = "XX";
        attribute :>> level [1] = other;
        attribute :>> custom_level [1] = "local rule";
        attribute :>> notice [0];
    }
}
