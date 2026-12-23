//! Jean-Luc, Mon Capitaine — {2}{U}{R}{W} — Legendary Creature — Human Officer
//! Oracle: Flying
//! Oracle: Federation — Faeries you control enter with an additional +1/+1 counter on them for each creature type among non-Borg creatures you already control.
//! Set: TRC #190 — Star Trek Commander | Scryfall ID: f8ce0f9a-a6d9-497d-bdca-2cf57f08a84c | Oracle ID: 3855cb66-2e29-4d4b-a752-214843b647ff
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_FAERIES: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::FAERIE),
    Filter::ControlledByYou,
]);
static NO_BORG: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::BORG)),
]);

card!(
    index = index::JEAN_LUC_MON_CAPITAINE,
    oracle_id = "3855cb66-2e29-4d4b-a752-214843b647ff",
    scryfall_id = "f8ce0f9a-a6d9-497d-bdca-2cf57f08a84c",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jean-Luc, Mon Capitaine",
        mana_cost = mana!("{2}{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::OFFICER],
        power = Some(5),
        toughness = Some(3)
    )],
    abilities = &[static_ability!(
        YOUR_FAERIES,
        Modifier::AdditionalCounterOnEntryByCount {
            kind: CounterKind::P1P1,
            count: PtCount::Of(&Amount::SubtypesAmong {
                kind: SubtypeKind::Creature,
                filter: &NO_BORG
            })
        }
    )],
);
