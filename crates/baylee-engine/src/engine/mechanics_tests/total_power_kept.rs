//! "Each player chooses any number of creatures they control with total power
//! 4 or less, then sacrifices all other creatures they control" (*Slaughter
//! the Strong*, CR 101.4).
//!
//! - A power below zero counts below zero (ruling of 19.01.2018).
//! - The active player chooses first, the others know what was chosen, and
//!   nothing goes before the last answer.

use super::*;
use baylee_cards_dsl::Filter;

const DOOM: u32 = 7679;
const GIANT: u32 = 7680;
const BEAR: u32 = 7681;
const HUSK: u32 = 7682;
const RELIC: u32 = 7683;

static DOOM_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::KeepTotalPowerAndSacrificeRest {
        filter: &Filter::CREATURE,
        at_most: 4,
    }],
    None,
)];

fn asked(mine: &[u32], theirs: &[u32]) -> Bench {
    let creature = |index, name, power| {
        card(
            index,
            creature_face(name, "{1}", power, 5),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_679,
        vec![
            artifact(DOOM, "Doom", DOOM_ABILITIES),
            artifact(RELIC, "Relic", &[]),
            creature(GIANT, "Giant", 5),
            creature(BEAR, "Bear", 2),
            creature(HUSK, "Husk", -1),
        ],
        [Seat::with(mine), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    let doom = the(&engine, ZoneLocation::Battlefield, DOOM);
    activate(&mut engine, me(), doom, 0);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
    engine
}

/// Who is asked, and how much the options weigh.
fn question(engine: &Bench) -> (PlayerId, Vec<i32>) {
    let Pending::ChooseCards {
        player,
        total: Some(total),
        min: 0,
        prompt: crate::choice::ChoicePrompt::KeepPermanents,
        ..
    } = engine.pending()
    else {
        panic!("a choice of what to keep: {:?}", engine.pending())
    };
    assert_eq!((total.at_least, total.at_most), (None, Some(4)));
    let mut weights = total.weights.clone();
    weights.sort_unstable();
    (*player, weights)
}

fn keep(engine: &mut Bench, seat: PlayerId, objects: Vec<ObjectId>) -> bool {
    engine
        .apply(seat, PlayerAction::ChooseObjects { objects })
        .is_ok()
}

fn left(engine: &Bench, index: u32) -> usize {
    objects(engine, ZoneLocation::Battlefield, index).len()
}

#[test]
fn a_total_of_four_is_kept_and_the_rest_goes_at_once() {
    let mut engine = asked(&[DOOM, RELIC, GIANT, BEAR, BEAR, BEAR], &[BEAR, GIANT]);
    assert_eq!(question(&engine), (me(), vec![2, 2, 2, 5]));
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let mine: Vec<ObjectId> = bears
        .iter()
        .copied()
        .filter(|&id| engine.state().object(id).expect("there").controller == me())
        .collect();
    assert!(!keep(&mut engine, me(), mine.clone()), "six is too much");
    assert!(keep(&mut engine, me(), mine[..2].to_vec()));
    assert_eq!(question(&engine), (them(), vec![2, 5]));
    assert_eq!((left(&engine, GIANT), left(&engine, BEAR)), (2, 4));
    // Keeping nothing at all is any number too.
    assert!(keep(&mut engine, them(), vec![]));
    assert_eq!((left(&engine, GIANT), left(&engine, BEAR)), (0, 2));
    assert_eq!(left(&engine, RELIC), 1, "only creatures go");
    assert!(
        mine[..2]
            .iter()
            .all(|&id| engine.state().object(id).expect("there").zone == Zone::Battlefield)
    );
}

#[test]
fn a_power_below_zero_makes_room_and_who_has_no_creature_is_not_asked() {
    let mut engine = asked(&[DOOM, GIANT, HUSK], &[RELIC]);
    assert_eq!(question(&engine), (me(), vec![-1, 5]));
    let [giant, husk] = [GIANT, HUSK].map(|index| the(&engine, ZoneLocation::Battlefield, index));
    assert!(!keep(&mut engine, me(), vec![giant]));
    assert!(keep(&mut engine, me(), vec![giant, husk]));
    assert_eq!((left(&engine, GIANT), left(&engine, HUSK)), (1, 1));
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
}
