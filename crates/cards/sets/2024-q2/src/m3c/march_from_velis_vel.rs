//! March from Velis Vel — {2}{U} — Sorcery
//! Oracle: Choose a nonbasic land type. Each land you control of that type becomes a copy of target creature you control until end of turn and gains haste until end of turn.
//! Oracle: Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: M3C #48 — Modern Horizons 3 Commander | Scryfall ID: 32c2f269-e635-4459-a5a2-79e49c5401e5 | Oracle ID: 25ba6f57-3d50-4c3e-ab55-284e91d684a6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_THAT_TYPE: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::MatchesChosenTypeOfSource,
]);

card!(
    index = index::MARCH_FROM_VELIS_VEL,
    oracle_id = "25ba6f57-3d50-4c3e-ab55-284e91d684a6",
    scryfall_id = "32c2f269-e635-4459-a5a2-79e49c5401e5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "March from Velis Vel",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{4}{U}")),
    ),],
    abilities = &[spell!(
        &[
            Effect::ChooseNonbasicLandType,
            // Haste first: as copies the lands no longer have the type.
            Effect::continuous(
                &OF_THAT_TYPE,
                Modifier::AddKeyword(KeywordSet::HASTE),
                Duration::UntilEndOfTurn
            ),
            Effect::BecomeCopy {
                subject: TargetSlot::This,
                subject_filter: Some(&OF_THAT_TYPE),
                original: TargetSpec::Object(&Filter::YOUR_CREATURE),
                original_is_second_target: false,
                until_eot: true,
                mods: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
