//! Threefold Signal: scry 3, and replicate {3} for spells of exactly three
//! colors.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("bc48da27-77e0-440f-b47b-4bdea3c3cc5e")
}

/// "When this artifact enters, scry 3."
#[test]
fn it_scries_three_as_it_enters() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let top = kit::top_of(&e, P0, 3);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(cards.len(), 3);
    assert!(top.iter().all(|id| cards.contains(id)), "the top three");
}

/// "Each spell you cast that's exactly three colors has replicate {3}": a
/// permanent spell's copy becomes a token.
#[test]
fn a_three_color_creature_comes_twice() {
    let thoctar = index::WOOLLY_THOCTAR;
    let mut e = kit::game_now(SEED, &[card()], &[], &[thoctar], &[]);
    let pool = [
        (ManaColor::Red, 5),
        (ManaColor::Green, 1),
        (ManaColor::White, 1),
    ];
    kit::float(&mut e, P0, &pool);
    let spell = pay::cast_as(&mut e, P0, thoctar, CastModeKind::Normal);
    assert_eq!(
        pay::number(&e).2,
        (0, 1),
        "seven mana: once {{3}} beside {{R}}{{G}}{{W}}"
    );
    pay::say(&mut e, 1);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
    let count = |e: &Engine<RegistryLookup>| {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter(|&&id| pt(e, id) == (5, 4))
            .count()
    };
    assert_eq!(count(&e), 2, "the card and a token that is its copy");
}

/// Two colors are not three, and an opponent's spell is not yours.
#[test]
fn other_spells_have_no_replicate() {
    let wolf = index::WATCHWOLF;
    let mut e = kit::game_now(SEED, &[card()], &[], &[wolf], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5), (ManaColor::White, 1)]);
    let spell = pay::cast_as(&mut e, P0, wolf, CastModeKind::Normal);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "nothing is asked"
    );
    assert_eq!(kit::zone_of(&e, spell), Zone::Stack);

    let thoctar = index::WOOLLY_THOCTAR;
    let mut e = kit::game_now(SEED, &[], &[card()], &[thoctar], &[]);
    let pool = [
        (ManaColor::Red, 5),
        (ManaColor::Green, 1),
        (ManaColor::White, 1),
    ];
    kit::float(&mut e, P0, &pool);
    let spell = pay::cast_as(&mut e, P0, thoctar, CastModeKind::Normal);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "the opponent's Signal"
    );
    assert_eq!(kit::zone_of(&e, spell), Zone::Stack);
}
