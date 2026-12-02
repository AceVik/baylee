//! `crates/cards/sets/2004/src/chk/cursed_ronin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn cursed_ronin() -> CardIndex {
    card_index("23e98711-0b3f-446d-abcc-9b0378178feb")
}

/// Cursed Ronin ({3}{B} 1/1 Human Samurai):
/// "Bushido 1" and "{B}: This creature gets +1/+1 until end of turn."
#[test]
fn cursed_ronin_combines_bushido_one_with_black_shade_pump() {
    let mut e = lk::game(
        SEED,
        &[cursed_ronin()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let ronin = lk::obj(&e, lk::P0, cursed_ronin());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    assert_eq!(pt(&e, ronin), (1, 1));

    // Attack and get blocked by 3/3 Hill Giant -> Bushido 1 makes Ronin 2/2.
    let _ = lk::attack(&mut e, &[ronin]);
    lk::block(&mut e, &[(giant, ronin)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, ronin), (2, 2), "Bushido 1 gave +1/+1");

    // Pump twice with {B}{B} -> 4/4 kills Hill Giant and survives.
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    lk::use_ability(&mut e, lk::P0, cursed_ronin(), 1, &[], &[]);
    lk::use_ability(&mut e, lk::P0, cursed_ronin(), 1, &[], &[]);
    assert_eq!(pt(&e, ronin), (4, 4));

    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&e, lk::P0, cursed_ronin()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, ronin), (1, 1));
}
