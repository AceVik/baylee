#[test]
fn varchild_betrayer_of_kjeldor_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::VARCHILD_BETRAYER_OF_KJELDOR;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card], &[core], &[index::DOOM_BLADE], &[]);

    let victim = lk::obj(&e, P0, card);
    let target = lk::obj(&e, P1, core);
    let state = e.state();
    let rules = state
        .object(victim)
        .unwrap()
        .printed_abilities(&RegistryLookup);
    assert_eq!(rules.iter().filter(|a|matches!(a,baylee_cards_dsl::AbilityDef::Static(rule) if baylee_engine::eval::matches(&rule.filter,state,state.object(target).unwrap(),P0,victim))).count(),2);
    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    lk::cast_at(&mut e, P0, index::DOOM_BLADE, &[victim], &[]);
    assert_eq!(lk::obj(&e, P0, core), target);
}
