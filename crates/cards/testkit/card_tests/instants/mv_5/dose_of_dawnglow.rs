//! Dose of Dawnglow: life at once, and a blight outside the main phase.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const DOSE: CardIndex = index::DOSE_OF_DAWNGLOW;
const WURM: CardIndex = index::CRAW_WURM;

/// "Return target creature card from your graveyard to the battlefield. Then if
/// it isn't your main phase, blight 2": on their turn the only creature you
/// control takes the counters, the one that came back.
#[test]
fn the_blight_comes_only_outside_your_main_phase() {
    for mine in [true, false] {
        let mut e = kit::game_now(SEED, &[], &[], &[DOSE, WURM], &[]);
        let wurm = kit::into_graveyard(&mut e, P0, WURM);
        if !mine {
            pass_until(&mut e, |e| {
                e.state().turn.active == P1
                    && e.state().turn.phase == Phase::FirstMain
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
            });
        }
        kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        kit::announce(&mut e, P0, DOSE, 0, 0, &[wurm], &[]);
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
        });
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            assert!(!mine);
            kit::choose(&mut e, &[wurm]);
        }
        pass_until(&mut e, stack_is_empty);
        assert_eq!(pt(&e, wurm), if mine { (6, 4) } else { (4, 2) });
    }
}
