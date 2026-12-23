//! Maximum hand sizes as numbers (`Modifier::MaxHandSize`) and the counts
//! `PtCount::Of` and `PtCount::Sum`, against made-up cards.

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{
    Amount, Filter, HandSizeChange, Modifier, PlayerRel, PtCount, ZoneSel, counters, static_ability,
};

const TWO: u32 = 99_760;
const RAISE: u32 = 99_761;
const MISER: u32 = 99_762;
const LIMITLESS: u32 = 99_763;
const HOURS: u32 = 99_764;
const DEVOTEE: u32 = 99_765;
const RED: u32 = 99_766;
const ELVES: u32 = 99_767;
const DRAWN: u32 = 99_768;
const HOARD: u32 = 99_769;

const fn size(who: PlayerRel, change: HandSizeChange) -> AbilityDef {
    static_ability!(Filter::Any, Modifier::MaxHandSize { who, change })
}
static SET_TWO: &[AbilityDef] = &[size(PlayerRel::You, HandSizeChange::Set(PtCount::Fixed(2)))];
static PLUS_TWO: &[AbilityDef] = &[size(PlayerRel::You, HandSizeChange::Plus(2))];
static MINUS_FIVE: &[AbilityDef] = &[size(PlayerRel::EachOpponent, HandSizeChange::Minus(5))];
static NO_LIMIT: &[AbilityDef] = &[size(PlayerRel::EachPlayer, HandSizeChange::Unlimited)];
static BY_HOURS: &[AbilityDef] = &[size(
    PlayerRel::You,
    HandSizeChange::Set(PtCount::CountersOnThis(counters::HOUR)),
)];
static RED_DEVOTION: Amount = Amount::Devotion {
    who: PlayerRel::You,
    colors: baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Red]),
};
static AS_DEVOTED: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPTSeparate {
        power: PtCount::Of(&RED_DEVOTION),
        toughness: PtCount::Fixed(3),
    }
)];
static CREATURE_CARD: Filter = Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]);
static HERE_AND_GONE: PtCount = PtCount::Sum(
    &PtCount::YouControl(&Filter::CREATURE),
    &PtCount::InGraveyards {
        who: PlayerRel::You,
        filter: &CREATURE_CARD,
    },
);
static AS_MANY: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPT {
        count: HERE_AND_GONE,
        toughness_plus: 0,
    }
)];
static DRAWN_NOW: Amount = Amount::CardsDrawnThisTurn(PlayerRel::You);
static AS_DRAWN: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPTSeparate {
        power: PtCount::Of(&DRAWN_NOW),
        toughness: PtCount::Fixed(3),
    }
)];
static OTHERS: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]);
static THEIR_VALUES: Amount = Amount::TotalManaValueInZone {
    zone: ZoneSel::Battlefield,
    filter: &OTHERS,
};
static AS_DEAR: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPT {
        count: PtCount::Of(&THEIR_VALUES),
        toughness_plus: 0,
    }
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    vec![
        plain(TWO, artifact("Two"), SET_TWO),
        plain(RAISE, artifact("Raise"), PLUS_TWO),
        plain(MISER, artifact("Miser"), MINUS_FIVE),
        plain(LIMITLESS, artifact("Limitless"), NO_LIMIT),
        plain(HOURS, artifact("Hours"), BY_HOURS),
        plain(
            DEVOTEE,
            creature_face("Devotee", "{1}{R}{R}", 0, 3),
            AS_DEVOTED,
        ),
        plain(RED, creature_face("Red", "{R}", 1, 1), &[]),
        plain(ELVES, creature_face("Many", "{1}", 0, 0), AS_MANY),
        plain(DRAWN, creature_face("Drawn", "{1}", 0, 3), AS_DRAWN),
        plain(HOARD, creature_face("Hoard", "{5}", 0, 0), AS_DEAR),
    ]
}

fn board(seed: u64, mine: Seat, theirs: Seat) -> Bench {
    let mut engine = bench(seed, cards(), [mine, theirs]);
    to_main(&mut engine, me());
    engine
}

fn size_of(engine: &Bench, seat: PlayerId) -> Option<usize> {
    engine.state().maximum_hand_size(seat)
}

fn power(engine: &mut Bench, id: ObjectId) -> Option<i16> {
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state.refresh_characteristics();
    state.object(id).and_then(|o| o.characteristics().power)
}

fn put(engine: &mut Bench, id: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(id, zone, ZonePosition::Top, Cause::Effect)
        .expect("it moves");
}

/// CR 613.11: a number that sets the size and one that raises it apply in
/// timestamp order, so which came first decides.
#[test]
fn settings_and_changes_of_a_hand_size_apply_in_timestamp_order() {
    let later_raise = board(760, Seat::with(&[TWO, RAISE]), Seat::default());
    assert_eq!(size_of(&later_raise, me()), Some(4));
    assert_eq!(size_of(&later_raise, them()), Some(7), "yours alone");
    let later_set = board(761, Seat::with(&[RAISE, TWO]), Seat::default());
    assert_eq!(size_of(&later_set, me()), Some(2));
}

/// Two more than no maximum is no maximum, a later setting is one again,
/// and "each opponent" is everybody but the controller.
#[test]
fn no_maximum_stays_none_until_something_sets_one() {
    let raised = board(762, Seat::with(&[LIMITLESS, RAISE]), Seat::default());
    assert_eq!(
        (size_of(&raised, me()), size_of(&raised, them())),
        (None, None)
    );
    let set = board(763, Seat::with(&[LIMITLESS, TWO]), Seat::default());
    assert_eq!(
        (size_of(&set, me()), size_of(&set, them())),
        (Some(2), None)
    );
    let miser = board(764, Seat::with(&[MISER]), Seat::default());
    assert_eq!(
        (size_of(&miser, me()), size_of(&miser, them())),
        (Some(7), Some(2))
    );
    let two = board(765, Seat::with(&[MISER, MISER]), Seat::default());
    assert_eq!(size_of(&two, them()), Some(0), "not below zero (CR 107.1b)");
}

/// The number is counted when it is asked for, and it is what the cleanup
/// step discards down to (CR 402.2, 514.1).
#[test]
fn a_counted_hand_size_follows_its_count_into_the_cleanup() {
    let mut engine = board(
        766,
        Seat::with(&[HOURS]).holding(&[RED, RED, RED]),
        Seat::default(),
    );
    let hours = the(&engine, ZoneLocation::Battlefield, HOURS);
    assert_eq!(size_of(&engine, me()), Some(0));
    let state = engine.dev_state_mut(me()).expect("dev commands");
    let source = state.object_mut(hours).expect("the source");
    source.counters.add(counters::HOUR, 2);
    assert_eq!(size_of(&engine, me()), Some(2));
    let hand = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    let Pending::DiscardChoice { player, count } = engine.pending() else {
        unreachable!("walked to it");
    };
    assert_eq!((*player, usize::from(*count)), (me(), hand - 2));
}

/// CR 604.3, 700.5: devotion counts the permanent itself while it is one,
/// and off the battlefield only the others.
#[test]
fn devotion_as_a_power_counts_itself_only_on_the_battlefield() {
    let mut engine = board(
        767,
        Seat::with(&[DEVOTEE]).holding(&[RED, DEVOTEE]),
        Seat::default(),
    );
    let devotee = the(&engine, ZoneLocation::Battlefield, DEVOTEE);
    let in_hand = the(&engine, ZoneLocation::Hand(me()), DEVOTEE);
    let red = the(&engine, ZoneLocation::Hand(me()), RED);
    assert_eq!(power(&mut engine, devotee), Some(2));
    assert_eq!(power(&mut engine, in_hand), Some(2), "the other one's two");
    put(&mut engine, red, ZoneLocation::Battlefield);
    assert_eq!(power(&mut engine, devotee), Some(3));
    put(&mut engine, devotee, ZoneLocation::Graveyard(me()));
    assert_eq!(
        power(&mut engine, devotee),
        Some(1),
        "the red creature's one"
    );
}

/// "The number of … you control plus the number of … cards in your
/// graveyard": a creature that dies moves from one count to the other.
#[test]
fn two_counts_together_follow_both() {
    let mut engine = board(768, Seat::with(&[ELVES, RED, RED]), Seat::with(&[RED]));
    let many = the(&engine, ZoneLocation::Battlefield, ELVES);
    assert_eq!(power(&mut engine, many), Some(3));
    let red = objects(&engine, ZoneLocation::Battlefield, RED)
        .into_iter()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.controller == me())
        })
        .expect("one of mine");
    put(&mut engine, red, ZoneLocation::Graveyard(me()));
    assert_eq!(power(&mut engine, many), Some(3));
    put(&mut engine, red, ZoneLocation::Exile(me()));
    assert_eq!(power(&mut engine, many), Some(2));
}

/// The cards drawn this turn are a number that ends with the turn, and the
/// projection has to notice both ends of it.
#[test]
fn a_power_of_cards_drawn_this_turn_grows_and_ends_with_the_turn() {
    let mut engine = board(769, Seat::with(&[DRAWN]), Seat::default());
    let drawn = the(&engine, ZoneLocation::Battlefield, DRAWN);
    let before = power(&mut engine, drawn).expect("a creature");
    let state = engine.dev_state_mut(me()).expect("dev commands");
    let _ = state.draw_cards(me(), 2);
    assert_eq!(power(&mut engine, drawn), Some(before + 2));
    to_main(&mut engine, them());
    assert_eq!(power(&mut engine, drawn), Some(0));
}

/// "The total mana value of other creatures you control".
#[test]
fn a_total_mana_value_leaves_out_the_creature_itself() {
    let mut engine = board(770, Seat::with(&[HOARD, DEVOTEE, RED]), Seat::with(&[RED]));
    let hoard = the(&engine, ZoneLocation::Battlefield, HOARD);
    assert_eq!(power(&mut engine, hoard), Some(4));
}
