use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn chaos_harlequin_gets_the_modifier_for_the_exiled_card() {
    let harlequin_card = card_index("c8e96a51-24c9-4955-8bf0-6ef448fa8011");
    for (filler, empty_library, power) in [
        (mountain(), false, -2),
        (grizzly_bears(), false, 4),
        (mountain(), true, 4),
    ] {
        let mut engine = Duel::new(SEED, filler)
            .battlefield(0, &[harlequin_card, mountain()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, lk::P0);
        let harlequin = lk::obj(&engine, lk::P0, harlequin_card);
        if empty_library {
            let count = library_size(&engine, lk::P0);
            seed_graveyard(&mut engine, lk::P0, count);
        }
        let top = engine
            .state()
            .zones
            .list(ZoneLocation::Library(lk::P0))
            .last()
            .copied();
        let before = library_size(&engine, lk::P0);

        tap_all_mana(&mut engine, lk::P0);
        kit::activate_object(&mut engine, lk::P0, harlequin, 0);
        assert_eq!(pt(&engine, harlequin), (2, 4));
        assert_eq!(library_size(&engine, lk::P0), before);
        kit::resolve_the_stack(&mut engine, |_, _| None);

        assert_eq!(pt(&engine, harlequin), (power, 4));
        assert_eq!(
            library_size(&engine, lk::P0),
            before - usize::from(top.is_some())
        );
        if let Some(top) = top {
            assert_eq!(lk::zone_of(&engine, top), Zone::Exile);
        }
        reach_their_main_phase(&mut engine, lk::P1);
        assert_eq!(pt(&engine, harlequin), (2, 4));
    }
}
