//! `crates/cards/sets/2003/src/lgn/goblin_grappler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn goblin_grappler() -> CardIndex {
    card_index("48c1c84c-f690-42ce-9c5a-dd09b1e4197c")
}

/// Goblin Grappler ({R} 1/1 Goblin, Provoke):
/// accepting Provoke untaps a tapped opposing creature and forces it to block;
/// declining Provoke leaves it tapped so Goblin Grappler connects for 1 damage.
#[test]
fn goblin_grappler_provokes_tapped_creature_or_declines_to_deal_damage() {
    // Accepting Provoke untaps Llanowar Elves and forces a trade in combat.
    let mut e = lk::game(
        SEED,
        &[goblin_grappler()],
        &[index::LLANOWAR_ELVES],
        &[],
        &[],
    );
    let grappler = lk::obj(&e, lk::P0, goblin_grappler());
    let elves = lk::obj(&e, lk::P1, index::LLANOWAR_ELVES);
    assert!(keywords(&e, grappler).contains(KeywordSet::PROVOKE));

    lk::pass_once(&mut e);
    tap_all_mana(&mut e, lk::P1);
    assert!(lk::tapped(&e, elves));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(grappler, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[elves], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    assert!(!lk::tapped(&e, elves));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err()
    );
    lk::block(&mut e, &[(elves, grappler)]);
    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P0, goblin_grappler()).is_some());
    assert!(in_graveyard(&e, lk::P1, index::LLANOWAR_ELVES).is_some());

    // Declining Provoke leaves Llanowar Elves tapped so Grappler deals 1 combat damage.
    let mut e_no = lk::game(
        SEED,
        &[goblin_grappler()],
        &[index::LLANOWAR_ELVES],
        &[],
        &[],
    );
    let grappler_no = lk::obj(&e_no, lk::P0, goblin_grappler());
    let elves_no = lk::obj(&e_no, lk::P1, index::LLANOWAR_ELVES);

    lk::pass_once(&mut e_no);
    tap_all_mana(&mut e_no, lk::P1);
    let _ = lk::attackers_offered(&mut e_no);
    e_no.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(grappler_no, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e_no, &[elves_no], &[]);
    pass_until(&mut e_no, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e_no, false);
    lk::through_combat(&mut e_no);

    assert!(lk::tapped(&e_no, elves_no));
    assert_eq!(lk::life(&e_no, lk::P1), 19);
}
