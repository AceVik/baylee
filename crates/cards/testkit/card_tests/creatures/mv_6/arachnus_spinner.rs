//! Arachnus Spinner: a Spider tapped, a web from graveyard or library on
//! target creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8fea91ee-5849-4c46-8198-fd383d9a55e8")
}

/// "Tap an untapped Spider you control: Search your graveyard and/or library for
/// a card named Arachnus Web and put it onto the battlefield attached to target
/// creature. If you search your library this way, shuffle."
#[test]
fn a_web_from_the_graveyard_or_the_library() {
    let (web, angel) = (index::ARACHNUS_WEB, index::SERRA_ANGEL);
    for buried in [true, false] {
        let mut e = kit::game_now(SEED, &[card()], &[angel], &[web], &[]);
        let (spinner, target) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, angel));
        let web = if buried {
            kit::into_graveyard(&mut e, P0, web)
        } else {
            kit::put_on_top(&mut e, P0, web)
        };
        activate(&mut e, P0, card(), 0);
        kit::resolve_with(&mut e, &[target, spinner, web]);
        assert!(kit::tapped(&e, spinner), "it paid for itself");
        assert_eq!(
            e.state().object(web).unwrap().attached_to,
            Some(target),
            "buried: {buried}"
        );
    }
}
