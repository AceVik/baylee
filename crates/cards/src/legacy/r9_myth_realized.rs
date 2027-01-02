//! Myth Realized as rules revision 9 holds it: the power and toughness are set
//! by the effect and not by an ability it gives. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::NONCREATURE, Filter::ControlledByYou]);

card!(
    index = index::MYTH_REALIZED,
    oracle_id = "3a726e40-829c-47ec-81a7-58a04164fc3f",
    scryfall_id = "15afcabf-58a8-4650-a6cf-b7f2f01d0671",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Myth Realized",
        mana_cost = mana!("{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[Effect::AddCounter {
                kind: CounterKind::Lore,
                amount: Amount::Fixed(1)
            }]
        ),
        activated!(
            cost!("{2}{W}"),
            &[Effect::AddCounter {
                kind: CounterKind::Lore,
                amount: Amount::Fixed(1)
            }]
        ),
        activated!(
            cost!("{W}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::MONK),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::AVATAR),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::SetPTToCount(PtCount::CountersOnThis(CounterKind::Lore)),
                    Duration::UntilEndOfTurn
                )
            ]
        ),
    ],
);
