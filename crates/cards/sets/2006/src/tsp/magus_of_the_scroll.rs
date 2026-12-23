//! Magus of the Scroll — {R} — Creature — Human Wizard
//! Oracle: {3}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the chosen name, this creature deals 2 damage to any target.
//! Set: TSP #169 — Time Spiral | Scryfall ID: 6060cada-52bf-4ef2-8a26-8ba04dded458 | Oracle ID: 992df446-75a1-4174-9fde-9a912d332172
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MAGUS_OF_THE_SCROLL,
    oracle_id = "992df446-75a1-4174-9fde-9a912d332172",
    scryfall_id = "6060cada-52bf-4ef2-8a26-8ba04dded458",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Magus of the Scroll",
        mana_cost = mana!("{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{3}", TapSelf),
        &[
            Effect::ChooseCardName {
                player: PlayerRel::You,
                types: TypeSet::EMPTY,
                excluded_types: TypeSet::EMPTY,
                excluded_supertypes: SupertypeSet::EMPTY,
                remember: true
            },
            Effect::RevealRandomFromHand {
                who: PlayerRel::You,
                count: Amount::Fixed(1)
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Revealed(&Filter::NamedBySource)),
                    1
                ),
                then: &[Effect::DealDamage {
                    amount: Amount::Fixed(2),
                    target: TargetSpec::AnyTarget
                }],
                otherwise: &[]
            }
        ],
        target = Some(TargetSpec::AnyTarget)
    ),],
);
