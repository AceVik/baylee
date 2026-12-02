//! `crates/cards/sets/2006/src/gpt/niv_mizzet_the_firemind.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn niv_mizzet_the_firemind() -> CardIndex {
    card_index("959acb66-84ca-4535-bca2-ad591895735e")
}

/// Niv-Mizzet, the Firemind ({2}{U}{U}{R}{R} 4/4 Legendary Dragon Wizard):
/// "Flying."
/// "Whenever you draw a card, Niv-Mizzet deals 1 damage to any target."
/// "{T}: Draw a card."
#[test]
fn niv_mizzet_taps_to_draw_and_pings_on_each_card_drawn() {
    let mut e = lk::game(
        SEED,
        &[niv_mizzet_the_firemind()],
        &[index::GRIZZLY_BEARS],
        &[index::REACH_THROUGH_MISTS],
        &[],
    );
    let niv = lk::obj(&e, lk::P0, niv_mizzet_the_firemind());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    assert!(keywords(&e, niv).contains(KeywordSet::FLYING));

    // Ability 0: {T} draws 1 card -> triggers ability 1 for 1 damage to P1 (20 -> 19).
    activate(&mut e, lk::P0, niv_mizzet_the_firemind(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, niv));
    assert_eq!(hand_size(&e, lk::P0), 2);
    assert_eq!(lk::life(&e, lk::P1), 19);

    // Drawing from a spell (Reach Through Mists) also triggers Niv-Mizzet -> ping Grizzly Bears.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::damage_on(&e, bears), 1);
}
