#[test]
fn pyrophobia_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::PYROPHOBIA;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[index::GRIZZLY_BEARS], &[card], &[]);

    let spell = in_hand(&e, P0, card).unwrap();
    let coward = lk::obj(&e, P0, core);
    let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, P0, card, &[bear], &[]);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    let state = e.state();
    let rules = state
        .object(spell)
        .unwrap()
        .printed_abilities(&RegistryLookup);
    let baylee_cards_dsl::AbilityDef::Spell {
        effects:
            [
                ..,
                baylee_cards_dsl::Effect::CreateContinuousEffect { filter, .. },
            ],
        ..
    } = &rules[0]
    else {
        panic!("expected a blocking restriction")
    };
    assert!(baylee_engine::eval::matches(
        filter,
        state,
        state.object(coward).unwrap(),
        P0,
        spell
    ));
}
