//! Nautiloid Ship — {4} — Artifact — Vehicle (5/5)
//! It carries a graveyard off and lands its passengers one by one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("613a8774-165e-4cf6-ad43-124f9ffc9980")
}

/// "When this Vehicle enters, exile target player's graveyard. Whenever this
/// Vehicle deals combat damage to a player, you may put a creature card exiled
/// with this Vehicle onto the battlefield under your control."
#[test]
fn it_exiles_a_graveyard_and_puts_a_creature_of_it_on_your_side() {
    let (giant, wurm, bolt) = (index::HILL_GIANT, index::CRAW_WURM, index::LIGHTNING_BOLT);
    let theirs = [giant, bolt];
    let mut e = kit::game_now(SEED, &[wurm], &[], &[card()], &theirs);
    let [dead, spell] = theirs.map(|c| kit::into_graveyard(&mut e, P1, c));
    let pilot = kit::obj(&e, P0, wurm);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    for id in [dead, spell] {
        assert_eq!(kit::zone_of(&e, id), Zone::Exile);
    }

    kit::next_main(&mut e, P0);
    let (ship, before) = (kit::obj(&e, P0, card()), kit::life(&e, P1));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[pilot]);
    kit::settle(&mut e);
    kit::attack(&mut e, &[ship]);
    drive(
        &mut e,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::YesNo { player, .. } => {
                assert_eq!(*player, P0);
                Some(PlayerAction::YesNo(true))
            }
            Pending::ChooseCards { options, .. } => {
                assert_eq!(options.as_slice(), [dead], "the Bolt is no creature");
                Some(PlayerAction::ChooseObjects {
                    objects: vec![dead],
                })
            }
            _ => None,
        },
    );
    assert_eq!(kit::life(&e, P1), before - 5);
    assert_eq!(on_battlefield(&e, P0, giant), Some(dead));
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
}
