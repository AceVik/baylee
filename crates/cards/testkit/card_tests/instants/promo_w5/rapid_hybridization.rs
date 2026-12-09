//! `sets/2013/src/gtc/rapid_hybridization.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn rapid_hybridization() -> CardIndex {
    card_index("06692cd9-ac2f-4a32-8fd1-043ba3c0fe71")
}

/// Rapid Hybridization (`06692cd9-ac2f-4a32-8fd1-043ba3c0fe71`) — {U} Instant:
/// "Destroy target creature. It can't be regenerated. That creature's controller creates a 3/3
/// green Frog Lizard creature token."
#[test]
fn rapid_hybridization_ignores_regeneration_and_gives_controller_frog_lizard_token() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::LOTLETH_TROLL],
        &[rapid_hybridization()],
        &[],
    );
    let troll = lk::obj(&e, P1, index::LOTLETH_TROLL);

    // P1 puts a regeneration shield on Lotleth Troll during P1's main phase.
    reach_their_main_phase(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut e, P1, index::LOTLETH_TROLL, 1, &[], &[]);

    // P1 passes priority; P0 casts Rapid Hybridization, bypassing regeneration.
    lk::pass_once(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, P0, rapid_hybridization(), &[troll], &[]);

    assert_eq!(
        lk::zone_of(&e, troll),
        Zone::Graveyard,
        "cannot be regenerated"
    );
    let tokens: Vec<ObjectId> = e
        .state()
        .battlefield_seen()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P1 && o.token.is_some())
        })
        .collect();
    assert_eq!(
        tokens.len(),
        1,
        "destroyed creature's controller gets one token"
    );

    let c = e.state().object(tokens[0]).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    assert!(c.subtypes.contains(subtypes::creature::FROG));
    assert!(c.subtypes.contains(subtypes::creature::LIZARD));
}
