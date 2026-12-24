//! `cards/sorceries/mv_3/aggressive_sabotage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

fn sabotage() -> CardIndex {
    card_index("a47ff11e-dbcf-45b1-a13d-fff677ea42c9")
}

/// Aggressive Sabotage of player 0, with Swamps and a Mountain, on its way to
/// the stack at `revision`: the kicker is answered and the player is still to
/// be named. Both hands hold three more cards.
#[track_caller]
fn announced(revision: u16, kicked: bool) -> (Engine<RegistryLookup>, Vec<PlayerId>) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[swamp(), swamp(), swamp(), mountain()],
        &[],
        &[sabotage(), forest(), island(), plains()],
        &[forest(), island(), plains()],
    );
    tap_all_mana(&mut e, lk::P0);
    cast_with_floating(&mut e, lk::P0, sabotage());
    lk::yes_no(&mut e, kicked);
    let Pending::ChoosePlayer {
        player,
        ref options,
        ..
    } = *e.pending()
    else {
        panic!("a target player was expected, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0, "the caster names the target");
    let offered = options.clone();
    (e, offered)
}

/// Aims the announced spell at `target` and lets it resolve: who discarded,
/// and what the spell cost each player in life.
#[track_caller]
fn resolved(mut e: Engine<RegistryLookup>, target: PlayerId) -> ([usize; 2], [i32; 2]) {
    let seats = [lk::P0, lk::P1];
    lk::aim_player(&mut e, target);
    let hands = seats.map(|seat| lk::cards_in_hand(&e, seat));
    let lives = seats.map(|seat| lk::life(&e, seat));
    let (asked, options) = lk::card_choice(&mut e);
    assert_eq!(asked, target, "the target chooses what it discards");
    lk::choose(&mut e, &options[..2]);
    lk::settle(&mut e);
    let went = |n: usize| hands[n] - lk::cards_in_hand(&e, seats[n]);
    let lost = |n: usize| lives[n] - lk::life(&e, seats[n]);
    ([went(0), went(1)], [lost(0), lost(1)])
}

/// "Target player discards two cards": the caster is a player too (CR 115.1,
/// 102.1), and the spell does to them what it does to an opponent.
#[test]
fn aggressive_sabotage_targets_any_player() {
    for (target, discarded) in [(lk::P0, [2, 0]), (lk::P1, [0, 2])] {
        let (e, offered) = announced(RULES_REVISION, false);
        assert_eq!(offered, [lk::P0, lk::P1]);
        assert_eq!(resolved(e, target), (discarded, [0, 0]), "not kicked");
    }
}

/// "If this spell was kicked, it deals 3 damage to that player": to the one it
/// targets, the caster included.
#[test]
fn aggressive_sabotage_kicked_damages_the_player_it_targets() {
    for (target, discarded, lost) in [(lk::P0, [2, 0], [3, 0]), (lk::P1, [0, 2], [0, 3])] {
        let (e, offered) = announced(RULES_REVISION, true);
        assert_eq!(offered, [lk::P0, lk::P1]);
        assert_eq!(resolved(e, target), (discarded, lost));
    }
}

/// `COMPAT(rules_revision 7)`: below it only an opponent was offered.
#[test]
fn below_revision_7_aggressive_sabotage_targets_only_an_opponent() {
    for revision in [0, 6] {
        let (e, offered) = announced(revision, true);
        assert_eq!(offered, [lk::P1], "revision {revision}");
        assert_eq!(resolved(e, lk::P1), ([0, 2], [0, 3]));
    }
}
