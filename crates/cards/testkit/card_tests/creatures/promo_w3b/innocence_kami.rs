//! `crates/cards/sets/2004/src/chk/innocence_kami.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn innocence_kami() -> CardIndex {
    card_index("dc9b963e-eae7-4919-a5a9-16aad04e4b22")
}

/// Innocence Kami ({3}{W}{W} 2/3 Spirit):
/// "{W}, {T}: Tap target creature."
/// "Whenever you cast a Spirit or Arcane spell, untap this creature."
#[test]
fn innocence_kami_taps_creatures_and_untaps_only_on_your_spirit_or_arcane() {
    let mut e = lk::game(
        SEED,
        &[innocence_kami()],
        &[index::HILL_GIANT, index::SCATHE_ZOMBIES],
        &[
            index::GRIZZLY_BEARS,
            index::LANTERN_KAMI,
            index::REACH_THROUGH_MISTS,
        ],
        &[index::LANTERN_KAMI],
    );
    let kami = lk::obj(&e, lk::P0, innocence_kami());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Tap Hill Giant using ability 1 ({W}, {T}).
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::use_ability(&mut e, lk::P0, innocence_kami(), 1, &[giant], &[]);
    assert!(lk::tapped(&e, giant));
    assert!(lk::tapped(&e, kami));

    // Casting a non-Spirit, non-Arcane spell does not untap Innocence Kami.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, lk::P0, index::GRIZZLY_BEARS, &[], &[]);
    assert!(lk::tapped(&e, kami));

    // Casting a Spirit spell untaps Innocence Kami.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LANTERN_KAMI, &[], &[]);
    assert!(!lk::tapped(&e, kami));

    // Tap Scathe Zombies, then cast an Arcane spell to untap Innocence Kami again.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::use_ability(&mut e, lk::P0, innocence_kami(), 1, &[zombies], &[]);
    assert!(lk::tapped(&e, zombies));
    assert!(lk::tapped(&e, kami));

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, index::REACH_THROUGH_MISTS, &[], &[]);
    assert!(!lk::tapped(&e, kami));

    // Tap Innocence Kami again and verify opponent's Spirit spell does NOT untap it.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::use_ability(&mut e, lk::P0, innocence_kami(), 1, &[giant], &[]);
    assert!(lk::tapped(&e, kami));

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P1, index::LANTERN_KAMI, &[], &[]);
    assert!(
        lk::tapped(&e, kami),
        "opponent's Spirit spell does not untap Innocence Kami"
    );
}
