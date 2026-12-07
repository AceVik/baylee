//! `cards/creatures/mv_1/nurturing_pixie.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nurturing_pixie() -> CardIndex {
    card_index("8ecd3743-7c32-41ce-9ac1-c8c855a47302")
}

/// `lk::game` at rules revision `revision`: the counter's reading changed
/// with revision 1, and a game below it plays as every record from before.
fn game_at(
    revision: u16,
    p0_board: &[CardIndex],
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, p0_board)
        .battlefield(1, p1_board)
        .hand(0, p0_hand)
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);
    e
}

const NOW: u16 = baylee_core::preset::RULES_REVISION;

/// Casts the Pixie off a floating {W} and stops at its enters trigger's
/// target choice, returning what that choice offers.
fn cast_to_its_target_choice(e: &mut Engine<RegistryLookup>) -> Vec<ObjectId> {
    lk::float(e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(e, lk::P0, nurturing_pixie());
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!("just waited for it")
    };
    options
}

/// Nurturing Pixie ({W} 1/1 Faerie Rogue): "When this creature enters,
/// return up to one target non-Faerie, nonland permanent you control to its
/// owner's hand. If a permanent was returned this way, put a +1/+1 counter on
/// this creature."
///
/// The counter is the Pixie's own. It was read as a counter on the ability's
/// target, which by then is in its owner's hand, so the Pixie stayed a 1/1
/// (owner's QA, 06.12.2026).
#[test]
fn nurturing_pixie_returns_a_permanent_you_control_and_grows_itself() {
    let mut e = game_at(
        NOW,
        &[plains(), grizzly_bears()],
        &[grizzly_bears()],
        &[nurturing_pixie()],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let theirs = lk::obj(&e, lk::P1, grizzly_bears());
    let land = lk::obj(&e, lk::P0, plains());

    let options = cast_to_its_target_choice(&mut e);
    let pixie = lk::obj(&e, lk::P0, nurturing_pixie());
    assert!(
        options.contains(&bears),
        "a creature you control is offered"
    );
    assert!(
        !options.contains(&theirs),
        "the opponent's creature is not a permanent you control"
    );
    assert!(!options.contains(&land), "a land is not offered");
    assert!(
        !options.contains(&pixie),
        "the Pixie itself is a Faerie and is not offered"
    );

    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert!(
        in_hand(&e, lk::P0, grizzly_bears()).is_some(),
        "the Bears went back to their owner's hand"
    );
    assert!(
        on_battlefield(&e, lk::P1, grizzly_bears()).is_some(),
        "the opponent's Bears stayed"
    );
    assert_eq!(
        counters_on(&e, pixie, CounterKind::P1P1),
        1,
        "a permanent was returned: the Pixie takes the counter"
    );
    assert_eq!(pt(&e, pixie), (2, 2));
}

/// "Up to one": choosing nothing returns nothing, and with nothing returned
/// this way the Pixie takes no counter.
#[test]
fn nurturing_pixie_without_a_target_takes_no_counter() {
    let mut e = game_at(NOW, &[plains(), grizzly_bears()], &[], &[nurturing_pixie()]);
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    let options = cast_to_its_target_choice(&mut e);
    assert!(options.contains(&bears), "the Bears could have been chosen");
    lk::aim(&mut e, &[], &[]);
    lk::settle(&mut e);

    let pixie = lk::obj(&e, lk::P0, nurturing_pixie());
    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Battlefield,
        "nothing returned"
    );
    assert_eq!(counters_on(&e, pixie, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, pixie), (1, 1));
}

/// Below rules revision 1 (every record from before the fix, the QA games
/// of 06.12.2026 among them) the Pixie plays as it was played: the Bears
/// go back, and the counter follows them and is lost.
#[test]
fn a_record_from_before_the_fix_plays_the_old_pixie() {
    let mut e = game_at(0, &[plains(), grizzly_bears()], &[], &[nurturing_pixie()]);
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    cast_to_its_target_choice(&mut e);
    let pixie = lk::obj(&e, lk::P0, nurturing_pixie());
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert!(in_hand(&e, lk::P0, grizzly_bears()).is_some());
    assert_eq!(counters_on(&e, pixie, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, pixie), (1, 1));
}
