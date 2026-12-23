//! Academy Researchers: an Aura from the hand comes down on the creature itself.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("df2d2c52-475b-4057-9cf8-7886700f0fae")
}

/// "When this creature enters, you may put an Aura card from your hand onto the battlefield attached
/// to this creature."
#[test]
fn an_aura_enters_attached_or_stays_in_hand() {
    let (strength, bears) = (index::HOLY_STRENGTH, index::GRIZZLY_BEARS);
    for wants in [true, false] {
        let mut e = kit::game_now(SEED, &[bears], &[], &[card(), strength, forest()], &[]);
        let aura = in_hand(&e, P0, strength).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut e, P0, card());
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!((asked, options), (P0, vec![aura]));
        kit::choose(&mut e, if wants { &[aura] } else { &[] });
        kit::settle(&mut e);
        let researchers = kit::obj(&e, P0, card());
        let host = e.state().object(aura).unwrap().attached_to;
        assert_eq!(host, wants.then_some(researchers));
        assert_eq!(pt(&e, researchers), if wants { (3, 4) } else { (2, 2) });
    }
}
