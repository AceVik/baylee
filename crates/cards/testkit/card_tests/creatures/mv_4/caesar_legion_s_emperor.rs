//! `caesar_legion_s_emperor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The sacrifice comes first and the two modes after it: two Soldiers join
/// the attack and are counted for the damage.
#[test]
fn a_sacrifice_buys_soldiers_and_damage() {
    let caesar = card_index("8e62d05a-6efd-4764-bca8-97895e0cb613");
    let mut e = lk::game_now(SEED, &[caesar, index::GRIZZLY_BEARS], &[], &[], &[]);
    let (emperor, bears) = (
        lk::obj(&e, P0, caesar),
        lk::obj(&e, P0, index::GRIZZLY_BEARS),
    );
    let life = lk::life(&e, P1);
    lk::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(emperor, baylee_core::ids::Defender::Player(P1))],
        },
    )
    .unwrap();
    for _ in 0..30 {
        if lk::life(&e, P1) < life {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { .. } => lk::pass_once(&mut e),
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseCards { .. } => lk::choose(&mut e, &[bears]),
            Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[P1]),
            Pending::ChoosePlayer { player, .. } => {
                e.apply(player, PlayerAction::ChoosePlayer(P1)).unwrap();
            }
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
                // The first and the third mode, each a bit of the set.
                let pick = options
                    .iter()
                    .find(|o| matches!(o.kind, baylee_engine::choice::CastModeKind::Modes(0b101)))
                    .expect("any two of the three");
                let index = usize::try_from(pick.index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(index)).unwrap();
            }
            Pending::ChooseBlockers { .. } => lk::block(&mut e, &[]),
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(lk::life(&e, P1), life - 2, "two creature tokens");
    let soldiers = tokens_of(&e, P0);
    assert_eq!(soldiers.len(), 2);
    assert!(soldiers.iter().all(|&soldier| lk::tapped(&e, soldier)));
    assert_eq!(e.state().combat.attackers().len(), 3);
}
