//! `cards/instants/mv_2/abeyance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn abeyance() -> CardIndex {
    card_index("6300de53-6e71-4f0e-87e1-b0acd25c59a8")
}

/// "Until end of turn, target player can't cast instant or sorcery spells, and
/// that player can't activate abilities that aren't mana abilities. Draw a
/// card." The locked player keeps mana abilities and a creature spell with
/// flash, the caster keeps everything, and the next turn is free. Below
/// revision 6 the card only drew.
#[test]
fn abeyance_locks_the_target_until_end_of_turn_and_draws() {
    for revision in [5, RULES_REVISION] {
        let locked = revision == RULES_REVISION;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PRODIGAL_SORCERER],
            &[index::PRODIGAL_SORCERER, index::LLANOWAR_ELVES],
            &[abeyance(), lightning_bolt()],
            &[lightning_bolt(), index::KING_CHEETAH],
        );
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
        cast_with_floating(&mut e, lk::P0, abeyance());
        lk::aim_player(&mut e, lk::P1);
        let (mine, theirs) = (library_size(&e, lk::P0), library_size(&e, lk::P1));
        lk::settle(&mut e);
        assert_eq!(library_size(&e, lk::P0), mine - 1, "the caster draws");
        assert_eq!(library_size(&e, lk::P1), theirs, "the target does not");

        // The caster is not bound by it.
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        assert!(lk::castable(&e, lk::P0, lightning_bolt()));
        assert!(lk::offered(&e, index::PRODIGAL_SORCERER, lk::P0, 0));

        // The target is, in every half of the sentence and no further.
        lk::pass_once(&mut e);
        lk::float(
            &mut e,
            lk::P1,
            &[(ManaColor::Red, 1), (ManaColor::Green, 4)],
        );
        assert_eq!(!lk::castable(&e, lk::P1, lightning_bolt()), locked);
        assert_eq!(
            !lk::offered(&e, index::PRODIGAL_SORCERER, lk::P1, 0),
            locked
        );
        assert!(lk::castable(&e, lk::P1, index::KING_CHEETAH));
        assert!(
            lk::offered(&e, index::LLANOWAR_ELVES, lk::P1, 0),
            "a mana ability stays"
        );

        reach_their_main_phase(&mut e, lk::P1);
        lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
        assert!(lk::castable(&e, lk::P1, lightning_bolt()));
        assert!(lk::offered(&e, index::PRODIGAL_SORCERER, lk::P1, 0));
    }
}
