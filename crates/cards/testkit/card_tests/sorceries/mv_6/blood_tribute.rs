#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_kicker_gains_the_life_actually_lost() {
    use baylee_engine::choice::CastModeKind;
    let card = index::BLOOD_TRIBUTE;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::VAMPIRE_NIGHTHAWK],
            &[],
            &[card],
            &[],
        );
        let vampire = lk::obj(&e, P0, index::VAMPIRE_NIGHTHAWK);
        lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        cast_with_floating(&mut e, P0, card);
        for _ in 0..6 {
            match e.pending() {
                Pending::YesNo { .. } => lk::yes_no(&mut e, true),
                Pending::ChooseCastMode { .. } => {
                    let mode = choose_cast_kind(&e, CastModeKind::Kicked);
                    e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
                }
                Pending::ChooseCards { .. } => lk::choose(&mut e, &[vampire]),
                Pending::ChoosePlayer { .. } => lk::aim_player(&mut e, P1),
                Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[P1]),
                _ => break,
            }
        }
        lk::settle(&mut e);
        assert!(lk::tapped(&e, vampire));
        assert_eq!(lk::life(&e, P1), 10);
        assert_eq!(lk::life(&e, P0), if revision >= 9 { 30 } else { 25 });
    }
}
