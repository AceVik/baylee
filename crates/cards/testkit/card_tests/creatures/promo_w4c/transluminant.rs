//! Transluminant — {1}{G} — Creature — Dryad Shaman (2/2)
//! "{W}, Sacrifice this creature: Create a 1/1 white Spirit creature token with flying at
//!  the beginning of the next end step."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn transluminant() -> CardIndex {
    card_index("f4d54a89-8409-4fbc-b01f-3b03f352820f")
}

#[test]
fn transluminant_creates_1_1_flying_spirit_token_at_beginning_of_next_end_step() {
    let mut e = lk::game(49, &[transluminant()], &[], &[], &[]);
    let before = e.state().zones.list(ZoneLocation::Battlefield).len();

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::use_ability(&mut e, lk::P0, transluminant(), 0, &[], &[]);
    assert!(in_graveyard(&e, lk::P0, transluminant()).is_some());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Battlefield).len(),
        before - 1
    );

    reach_their_main_phase(&mut e, lk::P1);
    let spirit = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == lk::P0 && !o.is_card())
        })
        .expect("1/1 Spirit token created at end step");
    assert_eq!(pt(&e, spirit), (1, 1));
    assert!(keywords(&e, spirit).contains(KeywordSet::FLYING));
}
