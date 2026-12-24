//! `cards/sorceries/mv_6/covetous_elegy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn elegy() -> CardIndex {
    card_index("dd69ef80-d30c-4b15-aec8-4154dc20cb25")
}

/// Player 0 casts Covetous Elegy with three Bears against three Bears and an
/// Ornithopter, keeps `mine` of them, and player 1 keeps `theirs`. What is left
/// of each side's creatures, and the Treasures player 0 has with whether each
/// is tapped.
#[track_caller]
fn played(revision: u16, mine: usize, theirs: usize) -> ([usize; 2], Vec<bool>) {
    let bears = [index::GRIZZLY_BEARS; 3];
    let across = [
        index::GRIZZLY_BEARS,
        index::GRIZZLY_BEARS,
        index::GRIZZLY_BEARS,
        index::ORNITHOPTER,
    ];
    let mut e = lk::game_at(revision, SEED, &bears, &across, &[elegy()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 5)],
    );
    cast_with_floating(&mut e, lk::P0, elegy());
    for (seat, keeps, has) in [(lk::P0, mine, 3), (lk::P1, theirs, 4)] {
        let (asked, options) = lk::card_choice(&mut e);
        assert_eq!(asked, seat, "each player chooses for themself");
        assert_eq!(options.len(), has, "among the creatures they control");
        let Pending::ChooseCards { min, max, .. } = *e.pending() else {
            unreachable!()
        };
        assert_eq!((min, max), (0, 2), "up to two");
        lk::choose(&mut e, &options[..keeps]);
    }
    lk::settle(&mut e);
    let creatures = |seat| {
        all_on_battlefield(&e, seat, index::GRIZZLY_BEARS).len()
            + all_on_battlefield(&e, seat, index::ORNITHOPTER).len()
    };
    assert_eq!(lk::token_names(&e, lk::P1), [""; 0], "the caster's alone");
    let names = lk::token_names(&e, lk::P0);
    assert!(names.iter().all(|name| name == "Treasure"), "{names:?}");
    let treasures = tokens_of(&e, lk::P0);
    let tapped = treasures.into_iter().map(|id| lk::tapped(&e, id)).collect();
    ([creatures(lk::P0), creatures(lk::P1)], tapped)
}

/// "Each player chooses up to two creatures they control, then sacrifices the
/// rest. Then you create a tapped Treasure token for each creature your
/// opponents control": one for each creature the opponent kept, none for the
/// caster's own, and every one of them enters tapped.
#[test]
fn covetous_elegy_makes_tapped_treasures_for_what_the_opponents_kept() {
    assert_eq!(played(RULES_REVISION, 1, 2), ([1, 2], vec![true; 2]));
    assert_eq!(played(RULES_REVISION, 2, 1), ([2, 1], vec![true]));
    assert_eq!(played(RULES_REVISION, 2, 0), ([2, 0], vec![]));
    assert_eq!(played(RULES_REVISION, 0, 0), ([0, 0], vec![]));
}

/// `COMPAT(rules_revision 7)`: below it the Treasures entered untapped.
#[test]
fn below_revision_7_covetous_elegy_makes_untapped_treasures() {
    for revision in [0, 6] {
        assert_eq!(played(revision, 1, 2), ([1, 2], vec![false; 2]));
    }
}

/// What player 1 loses to a Poison-Tip Archer ("Whenever another creature dies,
/// each opponent loses 1 life") that player 0 sacrifices to Covetous Elegy beside
/// two Bears, while player 1 keeps two of four creatures.
#[track_caller]
fn lost_to_a_watcher_that_dies_with_them(revision: u16) -> i32 {
    let mine = [
        index::POISON_TIP_ARCHER,
        index::GRIZZLY_BEARS,
        index::GRIZZLY_BEARS,
    ];
    let theirs = [index::GRIZZLY_BEARS; 4];
    let mut e = lk::game_at(revision, SEED, &mine, &theirs, &[elegy()], &[]);
    let before = lk::life(&e, lk::P1);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 5)],
    );
    cast_with_floating(&mut e, lk::P0, elegy());
    let (asked, options) = lk::card_choice(&mut e);
    assert_eq!((asked, options.len()), (lk::P0, 3));
    lk::choose(&mut e, &[]);
    let (asked, options) = lk::card_choice(&mut e);
    assert_eq!((asked, options.len()), (lk::P1, 4));
    lk::choose(&mut e, &options[..2]);
    lk::settle(&mut e);
    before - lk::life(&e, lk::P1)
}

/// "Each player chooses …, then sacrifices the rest": all choose in turn order,
/// and then every sacrifice happens at once (CR 101.4). A creature that leaves
/// with the others sees each of them die (CR 603.10a): two of its controller's
/// and two across the table.
#[test]
fn covetous_elegy_sacrifices_for_every_player_at_once() {
    for revision in [RULES_REVISION, 6, 0] {
        assert_eq!(lost_to_a_watcher_that_dies_with_them(revision), 4);
    }
}

/// Player 0 controls player 1's Ornithopter for as long as their Sower of
/// Temptation stays, keeps the Ornithopter and sacrifices the Sower. Player 1 is
/// asked with the three Bears they control and keeps two. Whether the Sower was
/// still there when they were asked, how many creatures they were asked about,
/// whether the Ornithopter lived, and how many Treasures player 0 made.
#[track_caller]
fn kept_across_a_borrowed_creature(revision: u16) -> (bool, usize, bool, usize) {
    let theirs = [
        index::ORNITHOPTER,
        index::GRIZZLY_BEARS,
        index::GRIZZLY_BEARS,
        index::GRIZZLY_BEARS,
    ];
    let hand = [index::SOWER_OF_TEMPTATION, elegy()];
    let mut e = lk::game_at(revision, SEED, &[], &theirs, &hand, &[]);
    let borrowed = all_on_battlefield(&e, lk::P1, index::ORNITHOPTER)[0];
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, lk::P0, index::SOWER_OF_TEMPTATION);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[borrowed], &[]);
    lk::settle(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 5)],
    );
    cast_with_floating(&mut e, lk::P0, elegy());
    let (asked, options) = lk::card_choice(&mut e);
    assert_eq!(
        (asked, options.len()),
        (lk::P0, 2),
        "the Sower and its loan"
    );
    lk::choose(&mut e, &[borrowed]);
    let (asked, options) = lk::card_choice(&mut e);
    assert_eq!(asked, lk::P1);
    let sower = !all_on_battlefield(&e, lk::P0, index::SOWER_OF_TEMPTATION).is_empty();
    let bears: Vec<_> = options
        .iter()
        .filter(|&&id| id != borrowed)
        .copied()
        .collect();
    lk::choose(&mut e, &bears[..2]);
    lk::settle(&mut e);
    assert!(all_on_battlefield(&e, lk::P0, index::SOWER_OF_TEMPTATION).is_empty());
    (
        sower,
        options.len(),
        !all_on_battlefield(&e, lk::P1, index::ORNITHOPTER).is_empty(),
        tokens_of(&e, lk::P0).len(),
    )
}

/// The first player's sacrifices wait for the second player's choice (CR 101.4).
/// So the creature the first player keeps is not player 1's to choose about yet;
/// it goes home with the Sower's end, and has its Treasure too.
#[test]
fn covetous_elegy_sacrifices_nothing_before_everybody_has_chosen() {
    assert_eq!(
        kept_across_a_borrowed_creature(RULES_REVISION),
        (true, 3, true, 3)
    );
}

/// `COMPAT(rules_revision 7)`: below it player 0 sacrificed before player 1 was
/// asked. The borrowed Ornithopter was home again by then, and player 1, who did not
/// choose it, had to sacrifice what player 0 had kept.
#[test]
fn below_revision_7_covetous_elegy_sacrificed_player_by_player() {
    for revision in [0, 6] {
        assert_eq!(
            kept_across_a_borrowed_creature(revision),
            (false, 4, false, 2)
        );
    }
}
