//! Numbers out of this turn: damage by whom it was dealt to, how many sources
//! dealt it, what opponents destroyed, and which resolution this one is.

use super::*;
use baylee_cards_dsl::{Amount, DamageTo, Filter, PlayerRel, TargetReq, TargetSpec, TurnDeed};

const TOOL: u32 = 99_610;
const IMP: u32 = 99_611;
const RELIC: u32 = 99_612;

const A_CREATURE: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)));
const A_PLAYER: Option<TargetReq> = Some(TargetReq::one(TargetSpec::AnyPlayer));

const fn damage(to: DamageTo) -> Amount {
    Amount::DamageThisTurn {
        to,
        by: &Filter::Any,
        combat: None,
    }
}

/// Of the noncreature Tool.
static TOOL_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: TargetSpec::AnyTarget,
        }],
        Some(TargetReq::one(TargetSpec::AnyTarget)),
    ),
    free(
        &[Effect::GainLife {
            amount: damage(DamageTo::Target),
        }],
        A_CREATURE,
    ),
    free(
        &[Effect::GainLife {
            amount: damage(DamageTo::Player(PlayerRel::TargetPlayerOrController)),
        }],
        A_PLAYER,
    ),
    free(
        &[Effect::GainLife {
            amount: Amount::DamageSourcesThisTurn {
                to: DamageTo::Player(PlayerRel::EachOpponent),
                by: &Filter::CREATURE,
            },
        }],
        None,
    ),
    free(
        &[Effect::GainLife {
            amount: Amount::ResolutionsThisTurn,
        }],
        None,
    ),
    free(
        &[Effect::GainLife {
            amount: Amount::TimesDoneThisTurn(
                PlayerRel::EachPlayer,
                &[TurnDeed::NoncreatureDestroyedByOpponent],
            ),
        }],
        None,
    ),
    free(
        &[Effect::Destroy {
            target: TargetSpec::Object(&Filter::Any),
            no_regen: false,
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
    ),
];

/// "{0}: This creature deals 2 damage to any target."
static IMP_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(2),
        target: TargetSpec::AnyTarget,
    }],
    Some(TargetReq::one(TargetSpec::AnyTarget)),
)];

fn board_at(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    let mut first = vec![TOOL];
    first.extend_from_slice(mine);
    let mut engine = bench_at(
        revision,
        830,
        vec![
            card(
                TOOL,
                face("Tool", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                TOOL_ABILITIES,
            ),
            card(
                IMP,
                creature_face("Imp", "{1}", 1, 5),
                KeywordSet::EMPTY,
                IMP_ABILITIES,
            ),
            card(
                RELIC,
                face("Relic", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(&first), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn board(mine: &[u32], theirs: &[u32]) -> Bench {
    board_at(baylee_core::preset::RULES_REVISION, mine, theirs)
}

/// Activates ability `index` of `source`, aimed at what is given, and lets it
/// resolve; how much life its controller gained.
fn use_it(
    engine: &mut Bench,
    source: ObjectId,
    index: u32,
    objects: &[ObjectId],
    players: &[PlayerId],
) -> i32 {
    let before = life(engine, me());
    activate(engine, me(), source, index);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: players.to_vec(),
                },
            )
            .expect("a legal target");
    }
    settle(engine, me());
    life(engine, me()) - before
}

fn tool(engine: &mut Bench, index: u32, objects: &[ObjectId], players: &[PlayerId]) -> i32 {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    use_it(engine, tool, index, objects, players)
}

#[test]
fn damage_is_counted_for_the_creature_or_the_player_it_was_dealt_to() {
    let mut engine = board(&[IMP], &[IMP]);
    let imps = objects(&engine, ZoneLocation::Battlefield, IMP);
    let (mine, theirs) = (imps[0], imps[1]);
    use_it(&mut engine, mine, 0, &[theirs], &[]);
    tool(&mut engine, 0, &[theirs], &[]);
    tool(&mut engine, 0, &[], &[them()]);
    assert_eq!(tool(&mut engine, 1, &[theirs], &[]), 3);
    assert_eq!(tool(&mut engine, 1, &[mine], &[]), 0);
    assert_eq!(tool(&mut engine, 2, &[], &[them()]), 1);
    assert_eq!(tool(&mut engine, 2, &[], &[me()]), 0);
}

/// CR 400.7: a creature that has left and come back is another object.
#[test]
fn damage_to_the_creature_it_was_before_is_not_damage_to_it() {
    let mut engine = board(&[IMP], &[]);
    let imp = the(&engine, ZoneLocation::Battlefield, IMP);
    tool(&mut engine, 0, &[imp], &[]);
    for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        engine
            .state
            .move_object(
                imp,
                zone,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Setup,
            )
            .unwrap();
    }
    engine.refresh_offer();
    let imp = the(&engine, ZoneLocation::Battlefield, IMP);
    assert_eq!(tool(&mut engine, 1, &[imp], &[]), 0);
}

#[test]
fn a_source_counts_once_however_often_it_dealt_damage() {
    let mut engine = board(&[IMP, IMP], &[]);
    let imps = objects(&engine, ZoneLocation::Battlefield, IMP);
    tool(&mut engine, 0, &[], &[them()]);
    assert_eq!(tool(&mut engine, 3, &[], &[]), 0, "the Tool is no creature");
    use_it(&mut engine, imps[0], 0, &[], &[them()]);
    use_it(&mut engine, imps[0], 0, &[], &[them()]);
    assert_eq!(tool(&mut engine, 3, &[], &[]), 1);
    use_it(&mut engine, imps[1], 0, &[], &[them()]);
    assert_eq!(tool(&mut engine, 3, &[], &[]), 2);
}

#[test]
fn a_resolution_knows_which_one_it_is() {
    let mut engine = board(&[], &[]);
    assert_eq!(tool(&mut engine, 4, &[], &[]), 1);
    assert_eq!(tool(&mut engine, 3, &[], &[]), 0, "another ability");
    assert_eq!(tool(&mut engine, 4, &[], &[]), 2);
    assert_eq!(tool(&mut engine, 4, &[], &[]), 3);
}

/// Destroyed by an opponent's ability and no creature; and below revision 6 a
/// game keeps no such list.
#[test]
fn a_permanent_an_opponent_destroyed_is_remembered() {
    let mut engine = board(&[RELIC], &[RELIC, IMP]);
    let relics = objects(&engine, ZoneLocation::Battlefield, RELIC);
    let imp = the(&engine, ZoneLocation::Battlefield, IMP);
    tool(&mut engine, 6, &[imp], &[]);
    tool(&mut engine, 6, &[relics[0]], &[]);
    assert_eq!(
        tool(&mut engine, 5, &[], &[]),
        0,
        "a creature, and one of your own"
    );
    tool(&mut engine, 6, &[relics[1]], &[]);
    assert_eq!(tool(&mut engine, 5, &[], &[]), 1);

    let mut old = board_at(5, &[], &[RELIC]);
    let relic = the(&old, ZoneLocation::Battlefield, RELIC);
    tool(&mut old, 6, &[relic], &[]);
    assert!(old.state().per_turn.deeds.items.is_empty());
}
