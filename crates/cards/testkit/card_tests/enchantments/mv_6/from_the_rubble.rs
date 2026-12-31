#[test]
fn from_the_rubble_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::FROM_THE_RUBBLE;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[], &[], &[card, core, index::LLANOWAR_ELVES], &[]);

    let elf = hand_to_graveyard(&mut e, P0, index::LLANOWAR_ELVES);
    hand_to_graveyard(&mut e, P0, core);
    lk::float(&mut e, P0, &[(ManaColor::White, 6)]);
    lk::cast_until_asked(&mut e, P0, card);
    e.apply(
        P0,
        PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::ELF),
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(pass_until_targets(&mut e, P0), [elf]);
    lk::aim(&mut e, &[elf], &[]);
    lk::settle(&mut e);
    assert!(on_battlefield(&e, P0, index::LLANOWAR_ELVES).is_some());
}
