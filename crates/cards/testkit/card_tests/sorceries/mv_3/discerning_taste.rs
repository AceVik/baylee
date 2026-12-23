//! Discerning Taste — {2}{B} — Sorcery
//! One card for the hand, and the best of what was thrown away is supper.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1896c513-ec48-4c8f-9acb-30bc6357fce2")
}

/// "Look at the top four cards of your library. Put one of them into your hand
/// and the rest into your graveyard. You gain life equal to the greatest power
/// among creature cards put into your graveyard this way." The card that was
/// taken and the one that was there before do not feed anybody.
#[test]
fn only_what_was_thrown_away_now_is_eaten() {
    let (wurm, giant, bears, bolt, dino) = (
        index::CRAW_WURM,
        index::HILL_GIANT,
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
        index::COLOSSAL_DREADMAW,
    );
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), wurm, giant, bears, bolt, dino],
        &[],
    );
    let _old = kit::into_graveyard(&mut e, P0, dino);
    let four = [wurm, giant, bears, bolt].map(|c| kit::put_on_top(&mut e, P0, c));
    let before = kit::life(&e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    let mut asked = 0;
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            options, min, max, ..
        } => {
            assert_eq!(
                (*min, *max, options.len()),
                (3, 3, 4),
                "all but the one for the hand"
            );
            asked += 1;
            Some(PlayerAction::ChooseObjects {
                objects: four[1..].to_vec(),
            })
        }
        _ => None,
    });
    assert_eq!(asked, 1);
    assert_eq!(kit::zone_of(&e, four[0]), Zone::Hand);
    for id in &four[1..] {
        assert_eq!(kit::zone_of(&e, *id), Zone::Graveyard);
    }
    assert_eq!(kit::life(&e, P0), before + 3);
}

/// With two cards left one of them still goes to the hand, and the last card of
/// all is not thrown away.
#[test]
fn a_short_library_still_feeds_the_hand() {
    for n in [1_usize, 2] {
        let (wurm, giant) = (index::CRAW_WURM, index::HILL_GIANT);
        let mut e = kit::game_now(SEED, &[], &[], &[card(), giant, wurm], &[]);
        let forests = library_size(&e, P0);
        seed_graveyard(&mut e, P0, forests);
        let kept = kit::put_on_top(&mut e, P0, giant);
        if n == 2 {
            kit::put_on_top(&mut e, P0, wurm);
        }
        let before = kit::life(&e, P0);
        kit::float(
            &mut e,
            P0,
            &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
        );
        cast_with_floating(&mut e, P0, card());
        drive(&mut e, stack_is_empty, |_, pending| match pending {
            Pending::ChooseCards { options, .. } => {
                assert_eq!(options.len(), n);
                let pick = options.iter().copied().find(|id| (*id == kept) == (n == 1));
                Some(PlayerAction::ChooseObjects {
                    objects: pick.into_iter().collect(),
                })
            }
            _ => None,
        });
        assert_eq!(kit::zone_of(&e, kept), Zone::Hand);
        assert_eq!(library_size(&e, P0), 0);
        assert_eq!(kit::life(&e, P0) - before, if n == 2 { 6 } else { 0 });
    }
}
