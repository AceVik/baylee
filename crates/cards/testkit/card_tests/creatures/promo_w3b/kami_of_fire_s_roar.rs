//! `crates/cards/sets/2004/src/chk/kami_of_fire_s_roar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kami_of_fire_s_roar() -> CardIndex {
    card_index("c247382f-821e-4f3c-9d34-450794ce74c3")
}

/// Kami of Fire's Roar ({3}{R} 2/3 Spirit):
/// "Whenever you cast a Spirit or Arcane spell, target creature can't block
/// this turn."
#[test]
fn kami_of_fire_s_roar_prevents_blocking_on_spirit_and_arcane_casts() {
    let mut e = lk::game(
        SEED,
        &[kami_of_fire_s_roar()],
        &[index::GRIZZLY_BEARS, index::SCATHE_ZOMBIES],
        &[index::LANTERN_KAMI, index::REACH_THROUGH_MISTS],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, kami_of_fire_s_roar());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Cast a Spirit spell -> target Grizzly Bears can't block this turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, index::LANTERN_KAMI);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    let offer = lk::attack(&mut e, &[kami]);
    assert!(
        !lk::may_block(&offer, bears, kami),
        "targeted Grizzly Bears cannot block this turn"
    );
    assert!(
        lk::may_block(&offer, zombies, kami),
        "untargeted Scathe Zombies can still block"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Next turn: Grizzly Bears can block again; casting Arcane stops Scathe Zombies.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(
        !keywords(&e, bears).contains(KeywordSet::CANT_BLOCK),
        "restriction expired at end of turn"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[zombies], &[]);
    lk::settle(&mut e);

    let offer = lk::attack(&mut e, &[kami]);
    assert!(lk::may_block(&offer, bears, kami));
    assert!(
        !lk::may_block(&offer, zombies, kami),
        "Arcane spell also triggers Kami of Fire's Roar"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
