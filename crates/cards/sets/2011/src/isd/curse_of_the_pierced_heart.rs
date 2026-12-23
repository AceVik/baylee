//! Curse of the Pierced Heart — {1}{R} — Enchantment — Aura Curse
//! Oracle: Enchant player
//! Oracle: At the beginning of enchanted player's upkeep, this Aura deals 1 damage to that player or a planeswalker that player controls.
//! Set: ISD #138 — Innistrad | Scryfall ID: 71010182-c004-4d18-adab-80319cd1e625 | Oracle ID: f22c3624-6bd5-4761-b8ad-ac301ad9351c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ITS_PLANESWALKER: Filter =
    Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByEnchantedPlayer]);

card!(
    index = index::CURSE_OF_THE_PIERCED_HEART,
    oracle_id = "f22c3624-6bd5-4761-b8ad-ac301ad9351c",
    scryfall_id = "71010182-c004-4d18-adab-80319cd1e625",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curse of the Pierced Heart",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA, subtypes::enchantment::CURSE],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyPlayer
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        // "That player or a planeswalker that player controls" is one choice of this
        // ability's controller: no planeswalker chosen is the player.
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EnchantedPlayer
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &ITS_PLANESWALKER,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::IfCondition {
                    condition: Condition::AmountCompare {
                        left: &Amount::RememberedCount,
                        op: AmountCmp::AtLeast,
                        right: &Amount::Fixed(1)
                    },
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[Effect::DealDamage {
                            amount: Amount::Fixed(1),
                            target: TargetSpec::EventObject
                        }]
                    }],
                    otherwise: &[Effect::DealDamage {
                        amount: Amount::Fixed(1),
                        target: TargetSpec::Player(PlayerRel::EnchantedPlayer)
                    }]
                }]
            }]
        ),
    ],
);
