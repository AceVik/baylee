//! Celestial Kirin — {2}{W}{W} — Legendary Creature — Kirin Spirit (3/3)
//! "Flying; Whenever you cast a Spirit or Arcane spell, destroy all permanents with that
//!  spell's mana value."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn celestial_kirin() -> CardIndex {
    card_index("a5f7967e-d357-4ab6-96ac-77262864f280")
}

fn araba_mothrider() -> CardIndex {
    baylee_core::generated::index::MURMURING_PHANTASM
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

#[test]
fn celestial_kirin_destroys_all_permanents_matching_cast_spirit_mana_value() {
    let mut e = lk::game(
        10,
        &[celestial_kirin(), plains(), grizzly_bears()],
        &[iron_myr(), savannah_lions()],
        &[araba_mothrider()],
        &[],
    );
    let kirin = lk::obj(&e, lk::P0, celestial_kirin());
    assert!(keywords(&e, kirin).contains(KeywordSet::FLYING));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, araba_mothrider());
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P1, iron_myr()).is_some());
    assert!(on_battlefield(&e, lk::P0, celestial_kirin()).is_some());
    assert!(on_battlefield(&e, lk::P0, plains()).is_some());
    assert!(on_battlefield(&e, lk::P1, savannah_lions()).is_some());
    assert!(on_battlefield(&e, lk::P0, araba_mothrider()).is_some());
}
