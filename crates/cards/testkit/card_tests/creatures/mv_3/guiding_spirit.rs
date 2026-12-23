//! `cards/creatures/mv_3/guiding_spirit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn guiding_spirit() -> CardIndex {
    card_index("c474b52f-2f50-416e-b6c2-07043c7b339d")
}

/// `Guiding Spirit` ({1}{W}{U}, 1/2 Angel Spirit, `Coverage::Partial`) enters
/// the battlefield with flying.
#[test]
fn guiding_spirit_enters_with_flying() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), island(), plains()])
        .hand(0, &[guiding_spirit()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, guiding_spirit());
    pass_until(&mut engine, stack_is_empty);
    let spirit = on_battlefield(&engine, p0, guiding_spirit()).unwrap();
    assert_eq!(pt(&engine, spirit), (1, 2));
    assert!(keywords(&engine, spirit).contains(KeywordSet::FLYING));
}

/// The finished card, from rules revision 6 on; the tests above play it as every
/// older record does.
mod finished {
    //! Guiding Spirit: a creature card on top of a graveyard goes back on top of
    //! the library.

    use super::*;
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    use kit::{P0, P1};

    fn card() -> CardIndex {
        card_index("c474b52f-2f50-416e-b6c2-07043c7b339d")
    }

    /// "{T}: If the top card of target player's graveyard is a creature card, put
    /// that card on top of that player's library."
    #[test]
    fn only_the_very_top_card_counts() {
        let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
        for covered in [false, true] {
            let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears, bolt]);
            let creature = kit::into_graveyard(&mut e, P1, bears);
            if covered {
                kit::into_graveyard(&mut e, P1, bolt);
            }
            kit::use_ability(&mut e, P0, card(), 0, &[], &[P1]);
            let zone = if covered {
                Zone::Graveyard
            } else {
                Zone::Library
            };
            assert_eq!(kit::zone_of(&e, creature), zone);
            assert_eq!(kit::top_of(&e, P1, 1) == [creature], !covered);
        }
    }
}
