//! Possessed Goat as rules revision 9 holds it: "activate only once" is an
//! exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::POSSESSED_GOAT,
    oracle_id = "821f4ff3-ebc7-4f47-ac35-d00093b6d35b",
    scryfall_id = "cd02b8ff-ff65-4a38-b8fb-f8dd130edbf7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Possessed Goat",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOAT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{3}", Discard(&Filter::Any)),
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3)
            },
            Effect::continuous(
                &Filter::This,
                Modifier::AddSubtype(subtypes::creature::DEMON),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddColor(ColorSet::from_slice(&[Color::Black])),
                Duration::Indefinitely
            )
        ],
        limit = ActivationLimit::Exhaust
    ),],
);
