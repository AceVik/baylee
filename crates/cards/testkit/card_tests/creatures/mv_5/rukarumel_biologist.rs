#[test]
fn rukarumel_biologist_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::RUKARUMEL_BIOLOGIST;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[], &[card], &[]);

    lk::float(&mut e, P0, &ManaColor::ALL.map(|c| (c, 1)));
    lk::cast_until_asked(&mut e, P0, card);
    e.apply(
        P0,
        PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::ELF),
    )
    .unwrap();
    lk::settle(&mut e);
    let id = lk::obj(&e, P0, card);
    let target = lk::obj(&e, P0, core);
    let state = e.state();
    let rules = state.object(id).unwrap().printed_abilities(&RegistryLookup);
    assert!(rules.iter().any(|a|matches!(a,baylee_cards_dsl::AbilityDef::Static(rule) if baylee_engine::eval::matches(&rule.filter,state,state.object(target).unwrap(),P0,id))));
}
