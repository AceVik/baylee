//! `cards/2002/src/ons/elvish_guidance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elvish_guidance() -> CardIndex {
    card_index("8d6b94d5-bb53-4941-8c6b-7ebef764c1ce")
}

fn fyndhorn_elves() -> CardIndex {
    card_index("df317532-7d36-40fd-938f-e972749c8792")
}

/// `Elvish Guidance` ({2}{G}, Enchantment — Aura):
/// Whenever enchanted land is tapped for mana, its controller adds {G} for each
/// Elf on the battlefield (counting both players' Elves, given to land's
/// controller).
#[test]
fn elvish_guidance_grants_green_per_elf_to_enchanted_lands_controller() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                llanowar_elves(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[mountain(), fyndhorn_elves()])
        .hand(0, &[elvish_guidance()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let their_mountain = on_battlefield(&engine, p1, mountain()).unwrap();
    cast_from_hand(&mut engine, p0, elvish_guidance());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![their_mountain],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let guidance = on_battlefield(&engine, p0, elvish_guidance()).unwrap();
    assert_eq!(
        aura_kit::attached_to(&engine, guidance),
        Some(their_mountain)
    );

    // P1 taps enchanted Mountain: gets {R} + 2 {G} (Llanowar Elves + Fyndhorn Elves, not Bears).
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(
            p1,
            PlayerAction::ActivateManaAbility {
                source: their_mountain,
            },
        )
        .unwrap();
    assert!(stack_is_empty(&engine));
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Green),
        2
    );
}
