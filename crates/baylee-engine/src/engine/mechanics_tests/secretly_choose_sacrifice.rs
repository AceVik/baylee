//! `Effect::SecretlyChooseSacrifice` against made-up cards: "you and target
//! opponent each secretly choose a creature that player controls. Then those
//! choices are revealed, and that player sacrifices those creatures."

use super::*;
use crate::event::{ChosenAction, GameEvent};
use baylee_cards_dsl::{
    Amount, Filter, Modifier, PlayerRel, TargetSpec, Trigger, static_ability, triggered as trigger,
};

/// "{0}: You and target opponent each secretly choose a creature that player
/// controls. ... Whenever an opponent sacrifices a creature, you gain 1 life."
const SCHEMER: u32 = 99_811;
const FIRST: u32 = 99_812;
const SECOND: u32 = 99_813;
/// A noncreature permanent.
const IDOL: u32 = 99_814;
/// "This creature can't be sacrificed."
const BOUND: u32 = 99_820;

static SCHEMES: &[AbilityDef] = &[
    free(
        &[Effect::SecretlyChooseSacrifice {
            choosers: PlayerRel::YouAndTargetOpponent,
            from: PlayerRel::Chosen,
            filter: &Filter::CREATURE,
        }],
        Some(TargetReq::one(TargetSpec::AnyOpponent)),
    ),
    trigger!(
        Trigger::Sacrificed {
            who: PlayerRel::EachOpponent,
            filter: &Filter::CREATURE,
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1)
        }]
    ),
];

static BOUNDS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CantBeSacrificed {
        opponents_only: false
    }
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    let relic = |name| face(name, "{0}", TypeSet::ARTIFACT);
    vec![
        card(SCHEMER, relic("Schemer"), none, SCHEMES),
        card(FIRST, creature_face("First", "{0}", 1, 1), none, &[]),
        card(SECOND, creature_face("Second", "{0}", 2, 2), none, &[]),
        card(IDOL, relic("Idol"), none, &[]),
        card(BOUND, creature_face("Bound", "{0}", 3, 3), none, BOUNDS),
    ]
}

fn board(theirs: &[u32]) -> Bench {
    let mut engine = bench(0x5EC, cards(), [Seat::with(&[SCHEMER]), Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Uses the Schemer against seat 1 and lets it resolve up to what it asks.
#[track_caller]
fn scheme(engine: &mut Bench) {
    let schemer = on_board(engine, SCHEMER);
    activate(engine, me(), schemer, 0);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![them()],
                },
            )
            .unwrap();
    }
    walk_until(engine, |e| {
        e.state().zones.stack_is_empty() || matches!(e.pending(), Pending::ChooseCards { .. })
    });
}

#[track_caller]
fn choose(engine: &mut Bench, seat: PlayerId, pick: ObjectId) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseObjects {
                objects: vec![pick],
            },
        )
        .expect("the choice came out of the offer");
}

/// Who was announced to have chosen what to sacrifice.
fn revealed(engine: &Bench) -> Vec<(PlayerId, Vec<ObjectId>)> {
    let entries = engine.journal().entries();
    entries
        .iter()
        .filter_map(|entry| match &entry.event {
            GameEvent::CardsChosen {
                player,
                cards,
                action: ChosenAction::Sacrifice,
            } => Some((*player, cards.clone())),
            _ => None,
        })
        .collect()
}

/// The second player is asked the same question, and every seat is shown the
/// same table and journal, whichever creature the first one chose; both
/// choices are announced once the second is made.
#[test]
fn what_the_first_player_chose_is_told_only_after_the_second_has_chosen() {
    let ask = |pick| {
        let mut engine = board(&[FIRST, SECOND, IDOL]);
        scheme(&mut engine);
        let pick = on_board(&engine, pick);
        choose(&mut engine, me(), pick);
        engine
    };
    let (mut engine, other) = (ask(FIRST), ask(SECOND));
    let (first, second) = (on_board(&engine, FIRST), on_board(&engine, SECOND));
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        panic!("seat 1 chooses next: {:?}", engine.pending());
    };
    assert_eq!((*player, options.len(), *min, *max), (them(), 2, 1, 1));
    assert!(options.contains(&first) && options.contains(&second));
    assert_eq!(
        format!("{:?}", engine.pending()),
        format!("{:?}", other.pending())
    );
    assert!(engine.held_choices().is_empty());
    assert_eq!(
        format!("{:?}", engine.journal().entries()),
        format!("{:?}", other.journal().entries())
    );
    assert_eq!(revealed(&engine), []);

    choose(&mut engine, them(), second);
    settle(&mut engine, me());
    assert_eq!(
        revealed(&engine),
        [(me(), vec![first]), (them(), vec![second])]
    );
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, FIRST), []);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, SECOND), []);
    on_board(&engine, IDOL);
    assert_eq!(life(&engine, me()), 22, "two creatures were sacrificed");
}

/// Both may name the same creature, which is sacrificed once.
#[test]
fn one_creature_chosen_twice_is_one_sacrifice() {
    let mut engine = board(&[FIRST, SECOND]);
    scheme(&mut engine);
    let first = on_board(&engine, FIRST);
    choose(&mut engine, me(), first);
    choose(&mut engine, them(), first);
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, FIRST), []);
    on_board(&engine, SECOND);
    assert_eq!(life(&engine, me()), 21);
}

/// A creature that can't be sacrificed may be chosen, for it is only then
/// that it is to be sacrificed, and it stays.
#[test]
fn a_creature_that_cannot_be_sacrificed_may_be_chosen_and_stays() {
    let mut engine = board(&[FIRST, BOUND]);
    scheme(&mut engine);
    let (first, bound) = (on_board(&engine, FIRST), on_board(&engine, BOUND));
    choose(&mut engine, me(), first);
    choose(&mut engine, them(), bound);
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, FIRST), []);
    assert_eq!(on_board(&engine, BOUND), bound);
    assert_eq!(life(&engine, me()), 21);
}

/// A player without a creature is asked nothing and neither is the other.
#[test]
fn without_a_creature_nobody_chooses() {
    let mut engine = board(&[IDOL]);
    scheme(&mut engine);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    on_board(&engine, IDOL);
    assert_eq!(life(&engine, me()), 20);
}

/// The player whose turn it is chooses first (CR 101.4).
#[test]
fn the_active_player_chooses_first() {
    let mut engine = board(&[FIRST, SECOND]);
    to_main(&mut engine, them());
    engine.apply(them(), PlayerAction::PassPriority).unwrap();
    scheme(&mut engine);
    let first = on_board(&engine, FIRST);
    choose(&mut engine, them(), first);
    choose(&mut engine, me(), first);
    walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
    assert_eq!(revealed(&engine).len(), 2);
}
