//! Mild-Mannered Librarian as rules revision 9 holds it: "activate only once"
//! is an exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MILD_MANNERED_LIBRARIAN,
    oracle_id = "fb7070ab-c234-4d54-8cdc-caf106bf24a6",
    scryfall_id = "5389663a-fe25-41b9-8c92-1f4d7721ffc2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mild-Mannered Librarian",
        mana_cost = mana!("{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{3}{G}"),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::ReplaceCreatureTypes(subtypes::creature::WEREWOLF),
                Duration::Indefinitely
            ),
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            },
            Effect::draw(1)
        ],
        limit = ActivationLimit::Exhaust
    ),],
);
