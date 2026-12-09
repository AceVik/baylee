//! `sets/2013/src/gtc/spell_rupture.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn spell_rupture() -> CardIndex {
    card_index("934c50aa-7d2e-4c9e-b91b-1e8c4055e1c6")
}

/// Spell Rupture (`934c50aa-7d2e-4c9e-b91b-1e8c4055e1c6`) — {1}{U} Instant:
/// "Counter target spell unless its controller pays {X}, where X is the greatest power among
/// creatures you control."
#[test]
fn spell_rupture_counters_when_controller_declines_greatest_power_tax() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
        &[spell_rupture()],
        &[index::DIVINATION],
    );
    reach_their_main_phase(&mut e, P1);

    lk::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
    lk::announce(&mut e, P1, index::DIVINATION, 0, 0, &[], &[]);
    let div = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    lk::announce(&mut e, P0, spell_rupture(), 0, 0, &[div], &[]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    assert!(matches!(
        e.pending(),
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayTax { mana: 3 },
            ..
        } if *player == P1
    ));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, div),
        Zone::Graveyard,
        "unpaid tax counters Divination"
    );
}

#[test]
fn spell_rupture_lets_spell_resolve_when_controller_pays_tax() {
    let mut e = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[],
        &[spell_rupture()],
        &[index::DIVINATION],
    );
    reach_their_main_phase(&mut e, P1);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(P1)).len();

    lk::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
    lk::announce(&mut e, P1, index::DIVINATION, 0, 0, &[], &[]);
    let div = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    lk::announce(&mut e, P0, spell_rupture(), 0, 0, &[div], &[]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    assert!(matches!(
        e.pending(),
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayTax { mana: 3 },
            ..
        } if *player == P1
    ));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, P1), 0, "P1 spent 3 floating mana on tax");
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P1)).len(),
        hand_before + 1,
        "Divination resolved and drew two cards"
    );
}
