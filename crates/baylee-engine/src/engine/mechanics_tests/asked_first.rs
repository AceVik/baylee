//! Instructions that ask several questions and act once: things chosen by one
//! player after another, a counter for each kind there is, a kind passed on.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, CountersOn, FallsOn, Fate, Filter, GroupChoice, GroupPick, OwnNumber,
    PlayerRel, Trigger, triggered,
};

const ALTAR: u32 = 99_605;
const CREATURE: u32 = 99_606;
const RELIC: u32 = 99_607;
const GOLEM: u32 = 99_608;

/// Creatures go to exile, one of each player's, and the first to choose is the
/// controller whoever's turn it is.
static ONE_CREATURE_EACH: GroupChoice = GroupChoice {
    players: PlayerRel::EachPlayer,
    you_choose: false,
    from_you: true,
    picks: &[GroupPick::one(&Filter::CREATURE)],
    falls_on: FallsOn::Chosen,
    fate: Fate::Exile,
};

/// An artifact and a creature of each opponent, chosen by the controller.
static YOU_CHOOSE_BOTH: GroupChoice = GroupChoice {
    players: PlayerRel::EachOpponent,
    you_choose: true,
    from_you: false,
    picks: &[
        GroupPick::one(&Filter::ARTIFACT),
        GroupPick::one(&Filter::CREATURE),
    ],
    falls_on: FallsOn::Chosen,
    fate: Fate::Destroy,
};

/// Up to one creature each stays; every other one phases out.
static UP_TO_ONE_STAYS: GroupChoice = GroupChoice {
    players: PlayerRel::EachPlayer,
    you_choose: false,
    from_you: false,
    picks: &[GroupPick {
        filter: &Filter::CREATURE,
        count: Amount::Fixed(1),
        up_to: true,
        or_hand: false,
    }],
    falls_on: FallsOn::TheRest(&Filter::CREATURE),
    fate: Fate::PhaseOut,
};

static ALTAR_ABILITIES: &[AbilityDef] = &[
    free(&[Effect::ChooseThenAllAtOnce(&ONE_CREATURE_EACH)], None),
    free(&[Effect::ChooseThenAllAtOnce(&YOU_CHOOSE_BOTH)], None),
    free(&[Effect::ChooseThenAllAtOnce(&UP_TO_ONE_STAYS)], None),
    free(
        &[Effect::CounterForEachKind {
            among: &Filter::CREATURE,
            or: CounterKind::P1P1,
        }],
        None,
    ),
    free(
        &[Effect::SpreadCounterKind {
            from: &Filter::CREATURE,
            to: &Filter::CREATURE,
        }],
        None,
    ),
    free(
        &[Effect::PutCountersByOwnNumber {
            on: CountersOn::Each(&Filter::CREATURE),
            kind: CounterKind::P1P1,
            number: OwnNumber::Toughness,
        }],
        None,
    ),
];

/// "Whenever another creature leaves the battlefield, you gain 1 life."
static WATCHES: &[AbilityDef] = &[triggered!(
    Trigger::LeavesBattlefield(&Filter::ANOTHER_CREATURE),
    &[Effect::gain_life(1)]
)];

fn third() -> PlayerId {
    PlayerId::new(2)
}

fn board(seed: u64, mine: &[u32], theirs: &[u32], thirds: &[u32]) -> Bench {
    let mut first = vec![ALTAR];
    first.extend_from_slice(mine);
    let mut engine = bench_now(
        seed,
        vec![
            card(
                ALTAR,
                face("Altar", "{1}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                ALTAR_ABILITIES,
            ),
            card(
                CREATURE,
                creature_face("Watching Creature", "{1}", 1, 2),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            card(
                RELIC,
                face("Relic", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                GOLEM,
                FaceDef {
                    types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
                    ..creature_face("Golem", "{1}", 1, 1)
                },
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(&first), Seat::with(theirs), Seat::with(thirds)],
    );
    to_main(&mut engine, me());
    engine
}

fn begin(engine: &mut Bench, index: u32) {
    let altar = the(engine, ZoneLocation::Battlefield, ALTAR);
    activate(engine, me(), altar, index);
}

/// Passes to the next question for cards: who is asked and among what.
fn asked(engine: &mut Bench) -> (PlayerId, Vec<ObjectId>) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    (player, options)
}

fn choose(engine: &mut Bench, objects: &[ObjectId]) {
    let (player, _) = asked(engine);
    engine
        .apply(
            player,
            PlayerAction::ChooseObjects {
                objects: objects.to_vec(),
            },
        )
        .expect("the objects were offered");
}

fn of(engine: &Bench, seat: PlayerId, index: u32) -> Vec<ObjectId> {
    let mut found = objects(engine, ZoneLocation::Battlefield, index);
    found.retain(|&id| engine.state().object(id).unwrap().controller == seat);
    found
}

fn here(engine: &Bench, id: ObjectId) -> bool {
    engine.state().object(id).unwrap().zone == crate::zone::Zone::Battlefield
}

fn set(engine: &mut Bench, id: ObjectId, kind: CounterKind, n: u16) {
    engine
        .state
        .object_mut(id)
        .expect("it is there")
        .counters
        .set(kind, n);
    engine.state.invalidate_projections();
    engine.refresh_offer();
}

fn count(engine: &Bench, id: ObjectId, kind: CounterKind) -> u16 {
    engine.state().object(id).unwrap().counters.get(kind)
}

/// CR 101.4, 603.10a: everybody chooses, then all of it leaves together, and
/// each that leaves sees the others leave.
#[test]
fn everything_leaves_together_after_the_last_choice() {
    let mut engine = board(
        820,
        &[CREATURE, CREATURE],
        &[CREATURE, CREATURE],
        &[CREATURE],
    );
    let before = [me(), them(), third()].map(|seat| life(&engine, seat));
    begin(&mut engine, 0);
    let mine = of(&engine, me(), CREATURE)[0];
    let theirs = of(&engine, them(), CREATURE)[1];
    assert_eq!(asked(&mut engine).0, me());
    choose(&mut engine, &[mine]);
    assert!(here(&engine, mine), "the others have not chosen");
    let held = engine.held_choices();
    assert_eq!(held.len(), 1, "but they know: {held:?}");
    assert_eq!((held[0].player, held[0].object), (me(), Some(mine)));
    let (player, options) = asked(&mut engine);
    assert_eq!(player, them());
    assert_eq!(options.len(), 2, "their own creatures");
    choose(&mut engine, &[theirs]);
    // The third player has one creature and no choice.
    settle(&mut engine, me());
    assert!(!here(&engine, mine) && !here(&engine, theirs));
    assert!(of(&engine, third(), CREATURE).is_empty());
    // Both of mine saw two others leave or three, both of theirs as well: the
    // two that left count each other, the two that stay count all three.
    let gained = [me(), them(), third()].map(|seat| life(&engine, seat));
    assert_eq!(
        [0, 1, 2].map(|seat| gained[seat] - before[seat]),
        [2 + 3, 2 + 3, 2]
    );
}

/// An artifact creature is the artifact, so that a creature is left for the
/// other word; and the controller of the effect is who chooses.
#[test]
fn one_object_is_chosen_for_one_word_only() {
    let mut engine = board(821, &[], &[GOLEM, CREATURE, CREATURE], &[GOLEM, RELIC]);
    let golem = of(&engine, them(), GOLEM)[0];
    let theirs = of(&engine, them(), CREATURE);
    begin(&mut engine, 1);
    let (player, options) = asked(&mut engine);
    assert_eq!(player, me());
    assert_eq!(options, theirs, "the golem is taken as the artifact");
    choose(&mut engine, &theirs[..1]);
    // The third player's golem is their only creature, so the relic is the
    // artifact and nobody is asked.
    settle(&mut engine, me());
    assert!(!here(&engine, golem) && !here(&engine, theirs[0]) && here(&engine, theirs[1]));
    assert!(of(&engine, third(), GOLEM).is_empty());
    assert!(of(&engine, third(), RELIC).is_empty());
}

#[test]
fn up_to_one_may_be_none_and_the_rest_phases_out() {
    let mut engine = board(822, &[CREATURE, CREATURE], &[CREATURE], &[]);
    let mine = of(&engine, me(), CREATURE);
    begin(&mut engine, 2);
    choose(&mut engine, &mine[..1]);
    assert_eq!(
        asked(&mut engine).0,
        them(),
        "even with one: they may keep none"
    );
    choose(&mut engine, &[]);
    settle(&mut engine, me());
    let seen: Vec<_> = engine.state().battlefield_seen().collect();
    assert!(seen.contains(&mine[0]) && !seen.contains(&mine[1]));
    assert_eq!(of(&engine, them(), CREATURE).len(), 1, "still a permanent");
    assert!(!seen.contains(&of(&engine, them(), CREATURE)[0]));
}

/// CR 800.4f: who has left chooses nothing, and the others' choices stand.
#[test]
fn a_player_who_leaves_while_asked_is_passed_over() {
    let mut engine = board(
        823,
        &[CREATURE],
        &[CREATURE, CREATURE],
        &[CREATURE, CREATURE],
    );
    let mine = of(&engine, me(), CREATURE)[0];
    let thirds = of(&engine, third(), CREATURE);
    begin(&mut engine, 0);
    assert_eq!(asked(&mut engine).0, them());
    engine
        .apply(them(), PlayerAction::Concede)
        .expect("a player may concede");
    assert_eq!(asked(&mut engine).0, third());
    choose(&mut engine, &thirds[..1]);
    settle(&mut engine, me());
    assert!(!here(&engine, mine) && !here(&engine, thirds[0]) && here(&engine, thirds[1]));
}

fn answer(engine: &mut Bench, yes: bool) {
    walk_until(engine, |e| matches!(e.pending(), Pending::YesNo { .. }));
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("the controller is asked");
}

/// CR 122.1: a kind is a kind, however many counters of it there are.
#[test]
fn each_kind_of_counter_is_asked_about_once() {
    let mut engine = board(824, &[CREATURE, CREATURE], &[], &[]);
    let mine = of(&engine, me(), CREATURE);
    set(&mut engine, mine[0], CounterKind::Charge, 3);
    set(&mut engine, mine[1], CounterKind::Charge, 1);
    set(&mut engine, mine[1], CounterKind::P1P1, 1);
    let altar = the(&engine, ZoneLocation::Battlefield, ALTAR);
    begin(&mut engine, 3);
    answer(&mut engine, true);
    let Pending::ChooseCounterKind { choices, .. } = engine.pending().clone() else {
        panic!("which of the two: {:?}", engine.pending());
    };
    assert_eq!(choices, [CounterKind::P1P1, CounterKind::Charge]);
    engine
        .apply(me(), PlayerAction::ChooseCounterKind(CounterKind::Charge))
        .expect("offered");
    // The other kind is the +1/+1 counter itself: yes is the whole answer.
    answer(&mut engine, true);
    settle(&mut engine, me());
    assert_eq!(count(&engine, altar, CounterKind::Charge), 1);
    assert_eq!(count(&engine, altar, CounterKind::P1P1), 1);
}

#[test]
fn a_kind_is_passed_on_to_the_others() {
    let mut engine = board(825, &[CREATURE, CREATURE], &[CREATURE], &[]);
    let mine = of(&engine, me(), CREATURE);
    let theirs = of(&engine, them(), CREATURE)[0];
    set(&mut engine, mine[0], CounterKind::Charge, 3);
    begin(&mut engine, 4);
    settle(&mut engine, me());
    assert_eq!(
        [mine[0], mine[1], theirs].map(|id| count(&engine, id, CounterKind::Charge)),
        [3, 1, 1]
    );
}

#[test]
fn each_object_reads_its_own_number() {
    let mut engine = board(826, &[CREATURE, CREATURE], &[GOLEM], &[]);
    let mine = of(&engine, me(), CREATURE);
    let golem = of(&engine, them(), GOLEM)[0];
    set(&mut engine, mine[1], CounterKind::P1P1, 2);
    begin(&mut engine, 5);
    settle(&mut engine, me());
    assert_eq!(
        [mine[0], mine[1], golem].map(|id| count(&engine, id, CounterKind::P1P1)),
        [2, 2 + 4, 1]
    );
}
