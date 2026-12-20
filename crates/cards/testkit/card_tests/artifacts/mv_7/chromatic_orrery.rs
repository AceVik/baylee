//! `artifacts/mv_7/chromatic_orrery.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn orrery() -> CardIndex {
    card_index("95c3976c-33f3-490b-bfd3-7f1af2fe0416")
}

fn castable(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> bool {
    let Pending::Priority { player, legal } = e.pending() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    let id = in_hand(e, seat, card).expect("the card is in hand");
    *player == seat && legal.castable.contains(&id)
}

/// "{T}: Add {C}{C}{C}{C}{C}." and "You may spend mana as though it were mana
/// of any color.": the five colorless pay Ball Lightning's {R}{R}{R} and
/// Savannah Lions' {W}, and the mana itself stays colorless.
#[test]
fn chromatic_orrery_pays_colored_costs_with_its_colorless_mana() {
    let mut e = lk::game_now(
        SEED,
        &[orrery()],
        &[],
        &[index::BALL_LIGHTNING, index::SAVANNAH_LIONS],
        &[],
    );
    activate(&mut e, P0, orrery(), 1);
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Colorless), 5);
    assert!(lk::tapped(&e, lk::obj(&e, P0, orrery())));
    lk::cast_at(&mut e, P0, index::BALL_LIGHTNING, &[], &[]);
    lk::cast_at(&mut e, P0, index::SAVANNAH_LIONS, &[], &[]);
    assert!(on_battlefield(&e, P0, index::BALL_LIGHTNING).is_some());
    assert!(on_battlefield(&e, P0, index::SAVANNAH_LIONS).is_some());
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Colorless), 1);
}

/// "You": the opponent's colorless mana pays no colored cost of theirs.
#[test]
fn chromatic_orrery_helps_its_controller_alone() {
    for (mine, theirs, works) in [
        (vec![orrery()], vec![], true),
        (vec![], vec![orrery()], false),
        (vec![], vec![], false),
    ] {
        let mut e = lk::game_now(SEED, &mine, &theirs, &[index::LIGHTNING_BOLT], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
        assert_eq!(castable(&e, P0, index::LIGHTNING_BOLT), works);
    }
}

/// "{5}, {T}: Draw a card for each color among permanents you control.":
/// white and black from one permanent each, white twice counts once, the
/// opponent's red not at all, and the colorless Orrery itself is no color.
#[test]
fn chromatic_orrery_draws_for_each_color_you_control() {
    for (mine, cards) in [
        (vec![orrery()], 0),
        (
            vec![
                orrery(),
                index::SAVANNAH_LIONS,
                index::WHITE_KNIGHT,
                index::GRIZZLY_BEARS,
            ],
            2,
        ),
    ] {
        let mut e = lk::game_now(SEED, &mine, &[index::BALL_LIGHTNING], &[], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
        let hand = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Hand(P0)).len();
        let before = hand(&e);
        lk::use_ability(&mut e, P0, orrery(), 2, &[], &[]);
        assert_eq!(hand(&e), before + cards);
        assert!(lk::tapped(&e, lk::obj(&e, P0, orrery())));
    }
}
