//! Vampire Nocturnus: a black card on top lifts every Vampire.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2109c49e-dc81-4a10-8265-3cf8c90db523")
}

/// The Sengir Vampire grows too, the Bears do not, and a green card ends it.
#[test]
fn a_black_card_on_top_lifts_the_vampires() {
    let (sengir, bears) = (index::SENGIR_VAMPIRE, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card(), sengir, bears], &[], &[], &[]);
    let own = kit::obj(&e, P0, card());
    for (top, lifted) in [(index::BLACK_KNIGHT, true), (index::GIANT_GROWTH, false)] {
        kit::put_on_top(&mut e, P0, top);
        kit::pass_once(&mut e);
        let plus = |p, t| if lifted { (p + 2, t + 1) } else { (p, t) };
        assert_eq!(pt(&e, own), plus(3, 3));
        assert_eq!(pt(&e, kit::obj(&e, P0, sengir)), plus(4, 4));
        assert_eq!(pt(&e, kit::obj(&e, P0, bears)), (2, 2));
        assert_eq!(keywords(&e, own).contains(KeywordSet::FLYING), lifted);
        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
        );
    }
}
