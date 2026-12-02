//! Sabertooth Alley Cat — {1}{R}{R} — Creature — Cat (2/1)
//! "This creature attacks each combat if able.
//!  {1}{R}: Creatures without defender can't block this creature this turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sabertooth_alley_cat() -> CardIndex {
    card_index("13d301d1-c1e1-4656-8700-3f1c1c7c4485")
}

fn tidewater_minion() -> CardIndex {
    card_index("80b4a9f7-008d-4979-a3df-7637fae68167")
}

#[test]
fn sabertooth_alley_cat_must_attack_and_evades_non_defenders_when_activated() {
    let mut e = lk::game(
        34,
        &[sabertooth_alley_cat()],
        &[grizzly_bears(), tidewater_minion()],
        &[],
        &[],
    );
    let cat = lk::obj(&e, lk::P0, sabertooth_alley_cat());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let minion = lk::obj(&e, lk::P1, tidewater_minion());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, sabertooth_alley_cat(), 1, &[], &[]);

    _ = lk::attackers_offered(&mut e);
    assert!(
        e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err()
    );
    let blocks = lk::declare(&mut e, &[cat]);
    assert!(!lk::may_block(&blocks, bears, cat));
    assert!(lk::may_block(&blocks, minion, cat));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);
}
