//! Dodgy Jalopy — {2}{G} — Artifact — Vehicle
//! Oracle: Trample
//! Oracle: Dodgy Jalopy's power is equal to the greatest mana value among creatures you control.
//! Oracle: Crew 3
//! Oracle: Scavenge {2}{G} ({2}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)
//! Set: NCC #58 — New Capenna Commander | Scryfall ID: 9b5617c2-6d23-4bfb-bc1f-c27f0cfdb022 | Oracle ID: 469d820d-b7a6-414a-af18-71c1b1e42da5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DODGY_JALOPY,
    oracle_id = "469d820d-b7a6-414a-af18-71c1b1e42da5",
    scryfall_id = "9b5617c2-6d23-4bfb-bc1f-c27f0cfdb022",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE.union(KeywordSet::SCAVENGE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dodgy Jalopy",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(0),
        toughness = Some(5),
    ),],
    abilities = &[
        crew!(3),
        AbilityDef::scavenge(mana!("{2}{G}")),
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPTSeparate {
                power: PtCount::GreatestManaValueAmong(&Filter::YOUR_CREATURE),
                toughness: PtCount::Fixed(5)
            }
        ),
    ],
);
