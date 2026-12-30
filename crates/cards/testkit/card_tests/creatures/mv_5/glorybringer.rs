//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn glorybringer_exerts_as_it_attacks() {
    exert_as_attacker(card_index("b75c3902-633e-4d24-acde-d7a9cc8f466e"));
}

#[test]
fn glorybringer_exert_cost_belongs_to_the_teammate_who_controls_it() {
    use super::{Pending, PlayerAction, legends_kit as lk};
    use baylee_engine::choice::YesNoPrompt;
    let card = card_index("b75c3902-633e-4d24-acde-d7a9cc8f466e");
    let mut e = lk::team_game_at(
        baylee_core::preset::RULES_REVISION,
        super::SEED,
        &[],
        &[card],
    );
    let dragon = lk::obj(&e, lk::P1, card);
    lk::team_attack(&mut e, &[dragon]);
    assert!(matches!(e.pending(), Pending::YesNo {
        player: lk::P1, prompt: YesNoPrompt::Exert { attacker }, ..
    } if *attacker == dragon));
    assert!(e.apply(lk::P0, PlayerAction::YesNo(true)).is_err());
    e.apply(lk::P1, PlayerAction::YesNo(true)).unwrap();
    assert!(lk::tapped(&e, dragon));
}
