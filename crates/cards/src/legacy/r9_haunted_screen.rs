//! Haunted Screen as rules revision 9 holds it: "activate only once" is an
//! exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HAUNTED_SCREEN,
    oracle_id = "49f92c0b-16ac-4cf0-8ec3-e3638990ee75",
    scryfall_id = "5e7d552f-a7ac-4a49-a582-9d378137005f",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Haunted Screen",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana_choice(&[ManaColor::White, ManaColor::Black])]),
        mana_ability!(
            cost!(TapSelf, PayLife(1)),
            &[Effect::mana_choice(&[
                ManaColor::Green,
                ManaColor::Blue,
                ManaColor::Red
            ])]
        ),
        activated!(
            cost!("{7}"),
            &[
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(7)
                },
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::SPIRIT),
                    Duration::Indefinitely
                ),
                Effect::continuous(&Filter::This, Modifier::SetPT(0, 0), Duration::Indefinitely)
            ],
            limit = ActivationLimit::Exhaust
        ),
    ],
);
