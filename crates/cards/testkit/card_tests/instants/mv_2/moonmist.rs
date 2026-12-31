#[test]
fn moonmist_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::MOONMIST;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[], &[card], &[]);

    let spell = in_hand(&e, P0, card).unwrap();
    let human = lk::obj(&e, P0, core);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, P0, card, &[], &[]);
    let state = e.state();
    let rules = state
        .object(spell)
        .unwrap()
        .printed_abilities(&RegistryLookup);
    let baylee_cards_dsl::AbilityDef::Spell {
        effects:
            [
                baylee_cards_dsl::Effect::SetState {
                    subject: baylee_cards_dsl::StateSubject::BattlefieldFilter(filter),
                    ..
                },
                ..,
            ],
        ..
    } = &rules[0]
    else {
        panic!("expected a transform instruction")
    };
    assert!(baylee_engine::eval::matches(
        filter,
        state,
        state.object(human).unwrap(),
        P0,
        spell
    ));
}
