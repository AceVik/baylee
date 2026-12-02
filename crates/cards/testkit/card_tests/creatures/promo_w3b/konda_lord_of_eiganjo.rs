//! `crates/cards/sets/2004/src/chk/konda_lord_of_eiganjo.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn konda_lord_of_eiganjo() -> CardIndex {
    card_index("efea2342-bb24-472a-acfb-1b9e012af91b")
}

/// Konda, Lord of Eiganjo ({5}{W}{W} 3/3 Legendary Human Samurai):
/// "Vigilance, indestructible. Bushido 5 (Whenever this creature blocks or
/// becomes blocked, it gets +5/+5 until end of turn.)"
#[test]
fn konda_lord_of_eiganjo_has_vigilance_bushido_5_and_indestructible() {
    let mut e = lk::game(
        SEED,
        &[konda_lord_of_eiganjo()],
        &[index::LEATHERBACK_BALOTH, index::GRIZZLY_BEARS],
        &[index::WRATH_OF_GOD],
        &[],
    );
    let konda = lk::obj(&e, lk::P0, konda_lord_of_eiganjo());
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    assert_eq!(pt(&e, konda), (3, 3));

    // Attack with Vigilance (stays untapped) into 4/5 Baloth -> Bushido 5 makes Konda 8/8.
    let offer = lk::attack(&mut e, &[konda]);
    assert!(!lk::tapped(&e, konda), "Vigilance keeps Konda untapped");
    assert!(lk::may_block(&offer, baloth, konda));
    lk::block(&mut e, &[(baloth, konda)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, baloth), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, konda), Zone::Battlefield);
    assert_eq!(pt(&e, konda), (8, 8));

    // Wrath of God destroys Bears, but Konda survives via Indestructible.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut e, lk::P0, index::WRATH_OF_GOD, &[], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, konda),
        Zone::Battlefield,
        "Indestructible survives Wrath of God"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, konda), (3, 3), "Bushido 5 expires at end of turn");
}
