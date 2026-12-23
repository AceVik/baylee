//! Overencumbered — {1}{W} — Enchantment — Aura
//! Oracle: Enchant opponent
//! Oracle: When this Aura enters, enchanted opponent creates a Clue token, a Food token, and a Junk token.
//! Oracle: At the beginning of combat on enchanted opponent's turn, that player may pay {1} for each artifact they control. If they don't, creatures can't attack this combat.
//! Set: PIP #18 — Fallout | Scryfall ID: 47058eaa-348d-4bbb-8df5-b931eba067f3 | Oracle ID: 54400ec3-f2ab-4cdf-9731-e04281bf7e90
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// The trigger comes on the enchanted opponent's turn, so the player whose
/// turn it is, is "that player".
static ARTIFACT_THEY_CONTROL: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::ControlledByActivePlayer]);

card!(
    index = index::OVERENCUMBERED,
    oracle_id = "54400ec3-f2ab-4cdf-9731-e04281bf7e90",
    scryfall_id = "47058eaa-348d-4bbb-8df5-b931eba067f3",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Overencumbered",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::AnyOpponent
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
        triggered!(
            Trigger::ETB,
            &[
                Effect::CreateTokensFor {
                    player: PlayerRel::EnchantedPlayer,
                    token: &generated_tokens::CLUE,
                    amount: Amount::Fixed(1)
                },
                Effect::CreateTokensFor {
                    player: PlayerRel::EnchantedPlayer,
                    token: &generated_tokens::FOOD,
                    amount: Amount::Fixed(1)
                },
                Effect::CreateTokensFor {
                    player: PlayerRel::EnchantedPlayer,
                    token: &generated_tokens::JUNK,
                    amount: Amount::Fixed(1)
                }
            ]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::EnchantedPlayer
            },
            &[Effect::PlayerMayPayManaEachThenElse {
                player: PlayerRel::ActivePlayer,
                each: mana!("{1}"),
                times: Amount::CountOf {
                    filter: &ARTIFACT_THEY_CONTROL,
                    zone: ZoneSel::Battlefield
                },
                paid: &[],
                unpaid: &[Effect::continuous(
                    &Filter::CREATURE,
                    Modifier::CantAttack,
                    Duration::UntilEndOfCombat
                )]
            }]
        ),
    ],
);
