//! Charismatic Conqueror: they tap what they play, or you get a Vampire.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3dcc35f3-74dc-46a8-8aa9-3411189f0547")
}

/// "Whenever an artifact or creature an opponent controls enters untapped,
/// they may tap that permanent. If they don't, you create a 1/1 white Vampire
/// creature token with lifelink."
#[test]
fn an_untapped_bear_or_a_vampire() {
    for taps in [true, false] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card()], &[index::SOL_RING], &[], &[bears]);
        let theirs = in_hand(&e, P1, bears).unwrap();
        kit::next_main(&mut e, P1);
        kit::float(
            &mut e,
            P1,
            &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
        );
        cast_with_floating(&mut e, P1, bears);
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!((asked, options), (P1, vec![theirs]), "that permanent only");
        kit::choose(&mut e, &[theirs][..usize::from(taps)]);
        kit::settle(&mut e);
        assert_eq!(kit::tapped(&e, theirs), taps);
        assert_eq!(tokens_of(&e, P0).len(), usize::from(!taps));
    }
}
