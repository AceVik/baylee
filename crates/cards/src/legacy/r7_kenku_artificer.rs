//! Kenku Artificer as rules revision 7 holds it: its target had to be the
//! player's own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::ARTIFACT,
    Filter::NONCREATURE,
    Filter::ControlledByYou,
]);

card!(
    index = index::KENKU_ARTIFICER,
    oracle_id = "e262b226-9463-40a9-95b2-fe2c3eafc043",
    scryfall_id = "20f30aca-5055-45f1-9121-e7a5675f07e4",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kenku Artificer",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BIRD, subtypes::creature::ARTIFICER],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3)
            },
            Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::ARTIFACT),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::CREATURE),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::ReplaceCreatureTypes(subtypes::creature::HOMUNCULUS),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddKeyword(KeywordSet::FLYING),
                Duration::Indefinitely
            ),
            Effect::continuous(&Filter::This, Modifier::SetPT(0, 0), Duration::Indefinitely)
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
    ),],
);
