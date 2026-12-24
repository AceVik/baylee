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
}

/// `COMPAT(rules_revision 7)`: below it the Treasures entered untapped.
#[test]
fn below_revision_7_covetous_elegy_makes_untapped_treasures() {
    for revision in [0, 6] {
        assert_eq!(played(revision, 1, 2), ([1, 2], vec![false; 2]));
    }
}
