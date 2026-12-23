//! Golgari Brownscale, played: dredged back into the hand it is worth two life.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("34242c44-a987-412c-9652-5242b9b5200c")
}

#[test]
fn dredging_it_gains_two_life_and_drawing_it_does_not() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let lizard = kit::into_graveyard(&mut e, P0, card());
    for dredge in [false, true] {
        pass_until(&mut e, |e| {
            e.state().turn.active == P0 && !matches!(e.pending(), Pending::Priority { .. })
        });
        let answer = e.pending().clone();
        match answer {
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(dredge)).unwrap();
            }
            Pending::ChooseCards { .. } => {
                kit::choose(&mut e, if dredge { &[lizard][..] } else { &[] });
            }
            other => panic!("dredge or draw, got {other:?}"),
        }
        kit::settle(&mut e);
        assert_eq!(
            kit::zone_of(&e, lizard),
            if dredge { Zone::Hand } else { Zone::Graveyard }
        );
        assert_eq!(kit::life(&e, P0), if dredge { 22 } else { 20 });
        pass_until(&mut e, |e| e.state().turn.active == P1);
    }
}
