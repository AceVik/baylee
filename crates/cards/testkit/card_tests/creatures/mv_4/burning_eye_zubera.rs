//! `burning_eye_zubera.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "If 4 or more damage was dealt to it this turn": three kill it as well, but
/// are too few.
#[test]
fn it_answers_four_damage_and_not_three() {
    let zubera = card_index("24bf8773-c8bb-494c-a0af-aef80f5b3d47");
    for (spell, life) in [(index::LIGHTNING_BOLT, 20), (index::FLAME_SLASH, 17)] {
        let mut e = lk::game_now(SEED, &[zubera], &[], &[spell], &[]);
        let id = lk::obj(&e, P0, zubera);
        lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, spell);
        lk::aim(&mut e, &[id], &[]);
        lk::go_on(&mut e);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            lk::aim(&mut e, &[], &[P1]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, id), Zone::Graveyard);
        assert_eq!(lk::life(&e, P1), life);
    }
}
