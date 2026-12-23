//! Burning of Xinye: four lands of mine, four of theirs, and then the fire.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3a3cec13-4766-40d2-88e0-41bcdd5249e9")
}

/// "You destroy four lands you control, then target opponent destroys four lands they control. Then
/// Burning of Xinye deals 4 damage to each creature."
#[test]
fn each_side_picks_its_own_four_and_every_creature_burns() {
    let (giant, wurm) = (index::HILL_GIANT, index::CRAW_WURM);
    let mine = [
        mountain(),
        mountain(),
        mountain(),
        forest(),
        forest(),
        giant,
    ];
    let theirs = [swamp(), swamp(), swamp(), island(), island(), wurm];
    let mut e = kit::game_now(SEED, &mine, &theirs, &[card()], &[]);
    let wurm = kit::obj(&e, P1, wurm);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);

    for (seat, three, two) in [(P0, mountain(), forest()), (P1, swamp(), island())] {
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!((asked, options.len()), (seat, 5), "their own lands only");
        let mut chosen = all_on_battlefield(&e, seat, three);
        chosen.push(all_on_battlefield(&e, seat, two)[0]);
        kit::choose(&mut e, &chosen);
    }
    kit::settle(&mut e);
    for (seat, three, two) in [(P0, mountain(), forest()), (P1, swamp(), island())] {
        assert_eq!(all_on_battlefield(&e, seat, three).len(), 0);
        assert_eq!(all_on_battlefield(&e, seat, two).len(), 1);
    }
    assert_eq!(on_battlefield(&e, P0, giant), None);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
}

/// Whoever has fewer than four loses all of them.
#[test]
fn a_player_with_fewer_lands_loses_them_all() {
    let theirs = [swamp(), island()];
    let mut e = kit::game_now(SEED, &[], &theirs, &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P1, 2));
    kit::choose(&mut e, &options);
    kit::settle(&mut e);
    assert_eq!(on_battlefield(&e, P1, swamp()), None);
    assert_eq!(on_battlefield(&e, P1, island()), None);
}
