//! `cards/creatures/mv_1/stature_size_shifter.rs`, played.
//!
//! Stature, Size Shifter ({U} 1/1): "Stature can't be blocked if her power is
//! 1 or less. Power-up — {X}{U}{U}: Put X +1/+1 counters on Stature.
//! (Activate each power-up ability only once. Reduce the cost by her mana
//! cost if she entered this turn.)"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::{HouseRules, RULES_REVISION};

fn stature_size_shifter() -> CardIndex {
    card_index("bd49a05c-ed51-4d69-ab9b-11192442ec17")
}

/// Stature and a Gray Ogre across the table, at p0's first main phase under
/// rules revision `revision`. The "can't be blocked" changed with revision
/// 1, and a game below it plays as every record from before.
fn game_at(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = Duel::new(SEED, island())
        .battlefield(0, &[stature_size_shifter()])
        .battlefield(1, &[gray_ogre()])
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);
    let stature = lk::obj(&e, lk::P0, stature_size_shifter());
    (e, stature)
}

/// Power-up for X = 2: two +1/+1 counters, so Stature is a 3/3.
fn power_up(e: &mut Engine<RegistryLookup>, stature: ObjectId) {
    lk::float(e, lk::P0, &[(ManaColor::Blue, 4)]);
    activate(e, lk::P0, stature_size_shifter(), 1);
    let Pending::ChooseNumber { player, max, .. } = e.pending().clone() else {
        panic!("X is asked for, got {:?}", e.pending());
    };
    assert!(max >= 2, "four blue pay X = 2");
    e.apply(player, PlayerAction::ChooseNumber(2))
        .expect("X = 2");
    lk::settle(e);
    assert_eq!(counters_on(e, stature, CounterKind::P1P1), 2);
    assert_eq!(pt(e, stature), (3, 3));
}

/// Whether the Ogre is offered as a blocker for the attacking Stature.
fn ogre_may_block(e: &mut Engine<RegistryLookup>, stature: ObjectId) -> bool {
    let ogre = lk::obj(e, lk::P1, gray_ogre());
    attack_and_collect_blocks(e, stature, lk::P1)
        .iter()
        .any(|b| b.blocker == ogre && b.attackers.contains(&stature))
}

/// A 1/1 Stature has power 1 or less: she can't be blocked.
#[test]
fn stature_with_power_1_cant_be_blocked() {
    let (mut e, stature) = game_at(RULES_REVISION);
    assert!(!ogre_may_block(&mut e, stature), "the 1/1 can't be blocked");
}

/// Powered up to a 3/3 she may be blocked. "Can't be blocked" is a
/// restriction read as blockers are declared (CR 509.1b), against Stature
/// as she stands then; read as a keyword granted in layer 6, it saw her
/// power before her counters, 1, and left her unblockable.
#[test]
fn a_powered_up_stature_may_be_blocked() {
    let (mut e, stature) = game_at(RULES_REVISION);
    power_up(&mut e, stature);
    assert!(!keywords(&e, stature).contains(KeywordSet::UNBLOCKABLE));
    assert!(ogre_may_block(&mut e, stature), "the 3/3 may be blocked");
}

/// Below rules revision 1 (every record from before the fix) Stature plays
/// as she was played: the 3/3 still can't be blocked.
#[test]
fn a_record_from_before_the_fix_plays_the_old_stature() {
    let (mut e, stature) = game_at(0);
    power_up(&mut e, stature);
    assert!(
        keywords(&e, stature).contains(KeywordSet::UNBLOCKABLE),
        "the old card grants the keyword"
    );
    assert!(
        !ogre_may_block(&mut e, stature),
        "revision 0 leaves the 3/3 unblockable"
    );
}
