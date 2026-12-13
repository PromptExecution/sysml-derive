enum def ConsentLevel {
    enum GuardianRequired;
    enum OptIn;
}

part def RegionConsent {
    attribute region : ScalarValues::String;
    attribute level : ConsentLevel;
    attribute notice : ScalarValues::String[0..1];
}

part def ConsentPolicy {
    attribute revision : ScalarValues::Natural;
    part regions : RegionConsent[*];
}

part 'currentPolicy' : ConsentPolicy [1] {
    attribute :>> revision [1] = 3;
    part :>> regions [3];
    part 'regions[0]' [1] :> regions {
        attribute :>> region [1] = "AU";
        attribute :>> level [1] = ConsentLevel::GuardianRequired;
        attribute :>> notice [1] = "Ask a parent.";
    }
    part 'regions[1]' [1] :> regions {
        attribute :>> region [1] = "EU";
        attribute :>> level [1] = ConsentLevel::GuardianRequired;
        attribute :>> notice [0];
    }
    part 'regions[2]' [1] :> regions {
        attribute :>> region [1] = "US-CA";
        attribute :>> level [1] = ConsentLevel::OptIn;
        attribute :>> notice [1] = "Enable \"optional\" sharing.";
    }
}
