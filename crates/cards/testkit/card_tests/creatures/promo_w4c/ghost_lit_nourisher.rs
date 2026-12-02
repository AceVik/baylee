//! Ghost-Lit Nourisher — {2}{G} — Creature — Spirit (2/1)
//! "{2}{G}, {T}: Target creature gets +2/+2 until end of turn.
//!  Channel — {3}{G}, Discard this card: Target creature gets +4/+4 until end of turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghost_lit_nourisher() -> CardIndex {
    card_index("acaed013-2e74-47e3-a687-084388b37a7b")
}

#[test]
fn ghost_lit_nourisher_pumps_from_battlefield_and_channels_from_hand() {
    let mut e = lk::game(
        19,
        &[ghost_lit_nourisher(), grizzly_bears()],
        &[],
        &[ghost_lit_nourisher()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2), (ManaColor::Colorless, 5)]);
    lk::use_ability(&mut e, lk::P0, ghost_lit_nourisher(), 0, &[bears], &[]);
    assert_eq!(pt(&e, bears), (4, 4));

    lk::use_ability(&mut e, lk::P0, ghost_lit_nourisher(), 1, &[bears], &[]);
    assert!(in_graveyard(&e, lk::P0, ghost_lit_nourisher()).is_some());
    assert_eq!(pt(&e, bears), (8, 8));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
}
