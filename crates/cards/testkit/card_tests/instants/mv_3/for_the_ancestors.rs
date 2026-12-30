#[test]
fn for_the_ancestors_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::FOR_THE_ANCESTORS;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[], &[], &[card, core], &[]);

    let target = lk::put_on_top(&mut e, P0, core);
    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    lk::cast_until_asked(&mut e, P0, card);
    e.apply(
        P0,
        PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::ELF),
    )
    .unwrap();
    lk::go_on(&mut e);
    let (_, options) = lk::card_choice(&mut e);
    assert!(options.contains(&target));
    lk::choose(&mut e, &[target]);
    lk::settle(&mut e);
    assert!(in_hand(&e, P0, core).is_some());
}
