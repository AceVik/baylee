//! `sets/2012/src/rtr/grisly_salvage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

fn grisly_salvage() -> CardIndex {
    card_index("a89ebf63-63c9-42cd-98b4-ec852cd9b0a8")
}

/// Grisly Salvage (`a89ebf63-63c9-42cd-98b4-ec852cd9b0a8`) — {B}{G} Instant:
/// "Reveal the top five cards of your library. You may put a creature or land card from among
/// them into your hand. Put the rest into your graveyard."
#[test]
fn grisly_salvage_reveals_five_offers_creature_or_land_and_mills_the_rest() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            grisly_salvage(),
            index::SHOCK,
            index::OPT,
            index::SOL_RING,
            index::GRIZZLY_BEARS,
            mountain(),
        ],
        &[],
    );
    let shock = hand_to_library_top(&mut e, P0, index::SHOCK);
    let opt = hand_to_library_top(&mut e, P0, index::OPT);
    let ring = hand_to_library_top(&mut e, P0, index::SOL_RING);
    let bears = hand_to_library_top(&mut e, P0, index::GRIZZLY_BEARS);
    let mtn = hand_to_library_top(&mut e, P0, mountain());

    lk::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, grisly_salvage());
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected dig choice, got {:?}", e.pending());
    };
    assert_eq!((player, min, max), (P0, 0, 1));
    assert_eq!(options.len(), 2, "only creature and land are legal picks");
    assert!(options.contains(&bears) && options.contains(&mtn));
    assert!(!options.contains(&shock) && !options.contains(&opt) && !options.contains(&ring));

    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
    for id in [mtn, shock, opt, ring] {
        assert_eq!(
            lk::zone_of(&e, id),
            Zone::Graveyard,
            "unchosen cards go to graveyard"
        );
    }
}
