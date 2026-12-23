//! "Until end of turn, whenever he deals combat damage to an opponent, he
//! deals that much damage to each other opponent."

use super::*;
use baylee_cards_dsl::{
    Amount, DelayedDuration, DelayedTriggerWhen, Filter, PlayerRel, TargetSpec, Trigger,
    TriggerRemember, activated,
};
use baylee_core::ids::Defender;

const FLAME: u32 = 99_935;
const IDLER: u32 = 99_936;

static FLAMES: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::RegisterDelayedTrigger {
        when: DelayedTriggerWhen::OnTrigger {
            trigger: &Trigger::DealsCombatDamageToOpponent(&Filter::This),
            watch: TriggerRemember::Source,
            duration: DelayedDuration::ThisTurn,
        },
        condition: None,
        targets: None,
        remember: TriggerRemember::None,
        effects: &[Effect::EventObjectDealsDamage {
            amount: Amount::EventAmount,
            target: TargetSpec::Player(PlayerRel::OtherOpponents),
        }],
    }]
)];

/// Two attackers, one of them with the ability, and lifelink to tell who
/// deals the damage. A turn later nothing is left of it.
#[test]
fn combat_damage_spreads_to_the_other_opponents() {
    let cards = vec![
        card(
            FLAME,
            creature_face("Flame", "{0}", 3, 3),
            KeywordSet::HASTE.union(KeywordSet::LIFELINK),
            FLAMES,
        ),
        card(
            IDLER,
            creature_face("Idler", "{0}", 2, 2),
            KeywordSet::HASTE,
            &[],
        ),
    ];
    let mut engine = bench_now(
        935,
        cards,
        [
            Seat::with(&[FLAME, IDLER]),
            Seat::with(&[]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let [flame, idler] = [FLAME, IDLER].map(|index| the(&engine, ZoneLocation::Battlefield, index));
    activate(&mut engine, me(), flame, 0);
    settle(&mut engine, me());
    let strike = |engine: &mut Bench| {
        walk_until(
            engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![
                        (flame, Defender::Player(them())),
                        (idler, Defender::Player(them())),
                    ],
                },
            )
            .expect("a legal attack");
        walk_until(engine, |e| {
            holds_priority_in(e, me(), crate::turn::Step::Main)
                && e.state().turn.phase == Phase::SecondMain
        });
        [0, 1, 2].map(|seat| life(engine, PlayerId::new(seat)))
    };
    assert_eq!(strike(&mut engine), [26, 15, 17], "three and three again");
    assert_eq!(strike(&mut engine), [29, 10, 17], "only that turn");
}
