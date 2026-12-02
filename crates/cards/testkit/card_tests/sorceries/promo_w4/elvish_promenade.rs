//! `cards/sorceries/promo_w4/elvish_promenade.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes};

// oracle_id = "7df3e379-c217-416e-a1c8-46338608c49e"
fn elvish_promenade() -> CardIndex {
    card_index("7df3e379-c217-416e-a1c8-46338608c49e")
}

/// `Elvish Promenade` (`{3}{G}`, Kindred Sorcery — Elf): carries the Kindred
/// type and Elf subtype, and creates a 1/1 green Elf Warrior token for each Elf
/// you control (ignoring non-Elves and opponent's Elves).
#[test]
fn elvish_promenade_creates_elf_warrior_tokens_for_controlled_elves() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                index::LLANOWAR_ELVES,
                index::ELVISH_MYSTIC,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::LLANOWAR_ELVES])
        .hand(0, &[elvish_promenade()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, elvish_promenade()).unwrap();
    let ch = engine.state().object(spell_id).unwrap().characteristics();
    assert!(ch.types.contains(TypeSet::KINDRED) && ch.types.contains(TypeSet::SORCERY));
    assert!(ch.subtypes.contains(subtypes::creature::ELF));

    let p0_forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| p0_forests.contains(&id));
    cast_with_floating(&mut engine, p0, elvish_promenade());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(
        tokens.len(),
        2,
        "created 2 tokens for 2 controlled Elves (ignoring Bears and P1's Elf)"
    );
    for &tok in &tokens {
        let tch = engine.state().object(tok).unwrap().characteristics();
        assert_eq!(pt(&engine, tok), (1, 1));
        assert_eq!(tch.colors, ColorSet::from_slice(&[Color::Green]));
        assert!(tch.subtypes.contains(subtypes::creature::ELF));
        assert!(tch.subtypes.contains(subtypes::creature::WARRIOR));
    }
}
