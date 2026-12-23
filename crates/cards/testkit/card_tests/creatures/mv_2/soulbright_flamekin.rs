//! Soulbright Flamekin: the third resolution of a turn may add eight red
//! mana.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7ea8426a-3b66-4fd0-9863-2b68d379671f")
}

/// "{2}: Target creature gains trample until end of turn. If this is the third
/// time this ability has resolved this turn, you may add
/// {R}{R}{R}{R}{R}{R}{R}{R}."
#[test]
fn only_the_third_resolution_offers_eight_red_mana() {
    let mut e = kit::game_now(SEED, &[card()], &[index::GRIZZLY_BEARS], &[], &[]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    for time in 1..=4 {
        kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[bears], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
        });
        let asked = matches!(e.pending(), Pending::YesNo { .. });
        assert_eq!(asked, time == 3, "resolution {time}");
        if asked {
            kit::yes_no(&mut e, true);
            assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 8);
        }
        assert!(keywords(&e, bears).contains(KeywordSet::TRAMPLE));
    }
}
