//! `pollen_remedy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// Three damage is divided, or six if a land was sacrificed as the spell was
/// cast: no more targets than that, and each gets its own shield.
#[test]
fn what_is_divided_depends_on_the_kicker() {
    let (remedy, bolt) = (index::POLLEN_REMEDY, index::LIGHTNING_BOLT);
    for kicked in [false, true] {
        let mut e = lk::game_now(SEED, &[basic_forest()], &[], &[remedy, bolt, bolt], &[]);
        let land = lk::obj(&e, P0, basic_forest());
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        let card = in_hand(&e, P0, remedy).unwrap();
        e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
        if let Pending::YesNo { player, .. } = e.pending().clone() {
            e.apply(player, PlayerAction::YesNo(kicked)).unwrap();
        } else if let Pending::ChooseCastMode {
            player, options, ..
        } = e.pending().clone()
        {
            let way = if kicked { options.len() - 1 } else { 0 };
            let way = usize::try_from(options[way].index).unwrap();
            e.apply(player, PlayerAction::ChooseMode(way)).unwrap();
        }
        let whole = if kicked { 6 } else { 3 };
        for _ in 0..6 {
            match e.pending().clone() {
                Pending::ChooseTargets { max, .. } => {
                    assert!(max <= whole, "{max} targets for {whole}");
                    lk::aim(&mut e, &[], &[P0]);
                }
                Pending::ChooseCards { options, min, .. } => {
                    lk::choose(&mut e, &options[..usize::from(min)]);
                }
                Pending::ChooseNumber { player, max, .. } => {
                    assert_eq!(max, whole);
                    e.apply(player, PlayerAction::ChooseNumber(max)).unwrap();
                }
                _ => break,
            }
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, land) == Zone::Graveyard, kicked);
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        for _ in 0..2 {
            lk::cast_at(&mut e, P0, bolt, &[], &[P0]);
        }
        assert_eq!(lk::life(&e, P0), if kicked { 20 } else { 17 });
    }
}
