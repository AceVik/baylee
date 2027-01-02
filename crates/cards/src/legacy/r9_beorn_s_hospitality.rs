//! Beorn's Hospitality as rules revision 9 holds it: the power and toughness
//! are set by the effect and not by an ability it gives. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BEORN_S_HOSPITALITY,
    oracle_id = "d9ed7252-11d1-432b-9101-ac08cd28826d",
    scryfall_id = "153ca57e-30f0-4ad7-ae9d-c55cbf0fd4c9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Beorn's Hospitality",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&Filter::YOUR_LAND),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        activated!(
            cost!("{5}{G}{G}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::BEAR),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::SetPTToCount(PtCount::YouControl(&Filter::YOUR_LAND)),
                    Duration::Indefinitely
                )
            ]
        ),
    ],
);
