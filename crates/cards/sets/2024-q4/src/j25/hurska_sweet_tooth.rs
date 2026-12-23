//! Hurska Sweet-Tooth — {2}{G} — Legendary Creature — Bear
//! Oracle: Whenever Hurska attacks, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Oracle: Whenever you gain life, you may pay {G/W}. When you do, target creature gets +X/+X until end of turn, where X is the amount of life you gained.
//! Set: J25 #53 — Foundations Jumpstart | Scryfall ID: 00841818-d46a-4865-a41c-daf627d10d1b | Oracle ID: 8d49b6a1-4ae2-4443-a6b3-9ef806cb6fc4
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HURSKA_SWEET_TOOTH,
    oracle_id = "8d49b6a1-4ae2-4443-a6b3-9ef806cb6fc4",
    scryfall_id = "00841818-d46a-4865-a41c-daf627d10d1b",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hurska Sweet-Tooth",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::BEAR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CreateToken {
                token: &generated_tokens::FOOD
            }]
        ),
        triggered!(
            Trigger::GainsLife(PlayerRel::You),
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{G/W}"),
                effects: &[Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Always,
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
                    remember: TriggerRemember::EventObject,
                    effects: &[Effect::PumpTarget {
                        power: Amount::EventAmount,
                        toughness: Amount::EventAmount,
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn
                    }]
                }]
            }]
        ),
    ],
);
