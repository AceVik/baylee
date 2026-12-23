//! The token copies of one instruction are made together (`resolve/tokens/
//! copy_batch.rs`): none of them meets another one as it enters (CR 614.12),
//! and a rule about created tokens sees all of them at once (CR 614.1a).
//! Below rules revision 6 they were made one after another, and a game of
//! that time still plays so.

use super::*;
use crate::choice::TargetPrompt;
use crate::object::Status;
use crate::turn::Step;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{
    Amount, CopyCleanup, Filter, KeywordSet, PlayerRel, ReplacementRule, TargetSpec, ZoneSel,
};
use baylee_core::preset::RULES_REVISION;

/// What makes the copies; each ability is one way to.
const MAKER: u32 = 99_800;
const BEAST: u32 = 99_801;
/// "You may have this enter as a copy of any creature on the battlefield."
const CLONE: u32 = 99_802;
/// Twice that many tokens instead.
const DOUBLER: u32 = 99_803;
/// "Creatures you control enter tapped."
const TAPPER: u32 = 99_804;

const fn copy(
    target: TargetSpec,
    amount: Amount,
    attacking: bool,
    haste_until_eot: bool,
    cleanup: CopyCleanup,
) -> Effect {
    Effect::CreateTokenCopy {
        target,
        controller: PlayerRel::You,
        amount,
        mods: &[],
        tapped: attacking,
        attacking,
        haste_until_eot,
        cleanup,
    }
}

const PLAIN: Effect = copy(
    TargetSpec::EventObject,
    Amount::Fixed(1),
    false,
    false,
    CopyCleanup::None,
);

const fn each(then: &'static [Effect]) -> Effect {
    Effect::RepeatEachObject {
        zone: ZoneSel::Battlefield,
        filter: &Filter::CREATURE,
        only_found: false,
        then,
    }
}

const EACH: u32 = 0;
const REMEMBERED: u32 = 1;
const ATTACKING: u32 = 2;
const TWICE: u32 = 3;

fn maker() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[
        free(&[each(&[PLAIN])], None),
        free(
            &[Effect::RememberTargetsThen {
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[PLAIN],
                }],
            }],
            Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2)),
        ),
        free(
            &[each(&[copy(
                TargetSpec::EventObject,
                Amount::Fixed(1),
                true,
                false,
                CopyCleanup::None,
            )])],
            None,
        ),
        free(
            &[copy(
                TargetSpec::Object(&Filter::CREATURE),
                Amount::Fixed(2),
                false,
                true,
                CopyCleanup::SacrificeAtNextEndStep,
            )],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
    ];
    card(
        MAKER,
        face("Copies Maker", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board(revision: u16, seats: [Seat; 2]) -> Bench {
    static CLONES: &[AbilityDef] = &[AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&Filter::CREATURE),
        mods: &[],
    }];
    static DOUBLES: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::DoubleTokenCreation {
            controller_filter: &Filter::ControlledByYou,
        },
    )];
    static TAPS: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::EnterTapped(
        &Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
    ))];
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{2}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        maker(),
        creature(BEAST, "Copies Beast", &[][..]),
        creature(CLONE, "Copies Clone", CLONES),
        creature(DOUBLER, "Copies Doubler", DOUBLES),
        creature(TAPPER, "Copies Tapper", TAPS),
    ];
    let mut engine = bench_at(revision, 9900, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn tokens(engine: &Bench) -> Vec<ObjectId> {
    let state = engine.state();
    state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| state.object(id).is_some_and(|o| o.card.is_none()))
        .collect()
}

fn name(engine: &Bench, id: ObjectId) -> String {
    let state = engine.state();
    let object = state.object(id).expect("an object");
    state.names.get(object.characteristics().name).to_string()
}

fn use_maker(engine: &mut Bench, ability: u32, targets: &[ObjectId]) {
    let source = the(engine, ZoneLocation::Battlefield, MAKER);
    activate(engine, me(), source, ability);
    if !targets.is_empty() {
        choose(engine, targets);
    }
}

fn choose(engine: &mut Bench, objects: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: vec![],
            },
        )
        .expect("offered");
}

fn to_copy_question(engine: &mut Bench) -> Vec<ObjectId> {
    walk_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets {
                reason: TargetPrompt::CopyOf,
                ..
            }
        )
    });
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        unreachable!("walked to it")
    };
    options.clone()
}

/// A copied Clone enters with the other copies, so it cannot be a copy of one
/// of them.
#[test]
fn a_copied_clone_is_no_copy_of_its_siblings() {
    for revision in [5, RULES_REVISION] {
        for ability in [EACH, REMEMBERED] {
            let mut engine = board(
                revision,
                [Seat::with(&[MAKER, BEAST, CLONE]), Seat::with(&[])],
            );
            let beast = the(&engine, ZoneLocation::Battlefield, BEAST);
            let clone = the(&engine, ZoneLocation::Battlefield, CLONE);
            let targets = [beast, clone];
            use_maker(
                &mut engine,
                ability,
                if ability == EACH { &[] } else { &targets },
            );
            let mut options = to_copy_question(&mut engine);
            options.retain(|id| !targets.contains(id));
            assert_eq!(
                options.len(),
                usize::from(revision < 6),
                "revision {revision}, ability {ability}: the copy of the Beast is there first"
            );
            choose(&mut engine, &[beast]);
            settle(&mut engine, me());
            let names: Vec<_> = tokens(&engine).iter().map(|&t| name(&engine, t)).collect();
            assert_eq!(names, ["Copies Beast", "Copies Beast"]);
        }
    }
}

/// A copied doubler doubles nothing that is made with it: twice the two
/// copies, not twice each of the later ones for every doubler there is.
#[test]
fn a_copied_doubler_does_not_double_its_siblings() {
    for (revision, made) in [(5, 10), (RULES_REVISION, 4)] {
        let mut engine = board(
            revision,
            [Seat::with(&[MAKER, DOUBLER, BEAST]), Seat::with(&[])],
        );
        use_maker(&mut engine, EACH, &[]);
        settle(&mut engine, me());
        assert_eq!(tokens(&engine).len(), made, "revision {revision}");
    }
}

/// The original taps what its own controller's creatures do; the copy would
/// tap this player's, and the ones that enter with it are not under it yet.
#[test]
fn a_copied_rule_about_entering_does_not_reach_its_siblings() {
    for (revision, tapped) in [(5, true), (RULES_REVISION, false)] {
        let mut engine = board(
            revision,
            [Seat::with(&[MAKER]), Seat::with(&[TAPPER, BEAST])],
        );
        use_maker(&mut engine, EACH, &[]);
        settle(&mut engine, me());
        let made = tokens(&engine);
        assert_eq!(made.len(), 2);
        let beast = made
            .into_iter()
            .find(|&id| name(&engine, id) == "Copies Beast")
            .expect("a copy of the Beast");
        let status = engine.state().object(beast).unwrap().status;
        assert_eq!(
            status.contains(Status::TAPPED),
            tapped,
            "revision {revision}"
        );
    }
}

/// Copies that enter attacking do so once all of them are there, the one that
/// asked what to be among them.
#[test]
fn copies_that_waited_for_each_other_attack() {
    for revision in [5, RULES_REVISION] {
        let mut engine = board(
            revision,
            [Seat::with(&[MAKER, BEAST, CLONE]), Seat::with(&[])],
        );
        let beast = the(&engine, ZoneLocation::Battlefield, BEAST);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::DeclareAttackers { .. })
        });
        let attack = PlayerAction::DeclareAttackers {
            attackers: vec![(beast, baylee_core::ids::Defender::Player(them()))],
        };
        engine.apply(me(), attack).expect("the Beast attacks");
        walk_until(&mut engine, |e| {
            holds_priority_in(e, me(), Step::DeclareAttackers)
        });
        use_maker(&mut engine, ATTACKING, &[]);
        to_copy_question(&mut engine);
        choose(&mut engine, &[beast]);
        settle(&mut engine, me());
        let made = tokens(&engine);
        assert_eq!(made.len(), 2);
        for id in made {
            let object = engine.state().object(id).unwrap();
            if revision >= 6 {
                assert!(object.status.contains(Status::TAPPED));
                assert!(engine.state().combat.is_attacking(id));
            }
        }
    }
}

/// Haste and the sacrifice at the next end step are about the permanents the
/// tokens become, also where a token waited for an answer. Below revision 6
/// they were about what had been there before, so nothing came of them.
#[test]
fn what_is_said_of_a_copy_that_waited_holds() {
    for (revision, holds) in [(5, false), (RULES_REVISION, true)] {
        let mut engine = board(
            revision,
            [Seat::with(&[MAKER, BEAST, CLONE]), Seat::with(&[])],
        );
        let beast = the(&engine, ZoneLocation::Battlefield, BEAST);
        let clone = the(&engine, ZoneLocation::Battlefield, CLONE);
        use_maker(&mut engine, TWICE, &[clone]);
        for _ in 0..2 {
            let options = to_copy_question(&mut engine);
            assert_eq!(options, [beast, clone], "revision {revision}");
            choose(&mut engine, &[beast]);
        }
        settle(&mut engine, me());
        let made = tokens(&engine);
        assert_eq!(made.len(), 2);
        for &id in &made {
            let object = engine.state().object(id).unwrap();
            assert_eq!(
                object
                    .characteristics()
                    .keywords
                    .contains(KeywordSet::HASTE),
                holds
            );
        }
        to_main(&mut engine, them());
        assert_eq!(tokens(&engine).is_empty(), holds, "revision {revision}");
    }
}
