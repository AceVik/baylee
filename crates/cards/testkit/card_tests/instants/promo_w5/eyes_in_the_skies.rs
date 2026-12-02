//! `sets/2012/src/rtr/eyes_in_the_skies.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

const P0: PlayerId = PlayerId::new(0);

fn eyes_in_the_skies() -> CardIndex {
    card_index("9697cd05-474e-46f3-8bcc-d4b6fb2059a1")
}

/// Eyes in the Skies (`9697cd05-474e-46f3-8bcc-d4b6fb2059a1`) — {3}{W} Instant:
/// "Create a 1/1 white Bird creature token with flying, then populate."
#[test]
fn eyes_in_the_skies_creates_bird_token_then_populates_it() {
    let mut e = lk::game(SEED, &[], &[], &[eyes_in_the_skies()], &[]);

    lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
    lk::cast_at(&mut e, P0, eyes_in_the_skies(), &[], &[]);

    let birds: Vec<ObjectId> = e
        .state()
        .battlefield_seen()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P0 && o.token.is_some())
        })
        .collect();
    assert_eq!(birds.len(), 2, "initial Bird token plus populated copy");

    for bird in birds {
        let c = e.state().object(bird).unwrap().characteristics();
        assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
        assert!(c.keywords.contains(KeywordSet::FLYING));
        assert!(c.subtypes.contains(subtypes::creature::BIRD));
    }
}
