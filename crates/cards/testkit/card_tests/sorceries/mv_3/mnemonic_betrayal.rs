use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn borrow_an_opponents_spell_with_off_color_mana_and_return_only_the_remainder() {
    let card = card_index("aa41e0e6-d04e-48d6-8450-02b972dd0bb1");
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[llanowar_elves()]);
    let spell = in_hand(&e, P1, llanowar_elves()).unwrap();
    seed_graveyard(&mut e, P0, 1);
    seed_graveyard(&mut e, P1, 1);
    let land = draw_kit::graveyard(&e, P1)[0];
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            spell,
            ZoneLocation::Graveyard(P1),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    let source = in_hand(&e, P0, card).unwrap();
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    assert_eq!(draw_kit::graveyard(&e, P0).len(), 1);
    for id in [land, spell, source] {
        assert_eq!(e.state().object(id).unwrap().zone, Zone::Exile);
    }
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!priority_offer(&e).lands.contains(&land));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, llanowar_elves()), spell);
    pass_until(&mut e, |e| {
        !stack_is_empty(e) || e.state().turn.active == P1
    });
    assert_eq!(e.state().turn.active, P0);
    kit::settle(&mut e);
    assert_eq!(draw_kit::graveyard(&e, P1), vec![land]);
    assert_eq!(e.state().object(source).unwrap().zone, Zone::Exile);
    assert_eq!(kit::obj(&e, P0, llanowar_elves()), spell);
}

#[test]
fn casting_the_last_card_in_response_makes_the_intervening_if_false() {
    let card = card_index("aa41e0e6-d04e-48d6-8450-02b972dd0bb1");
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[silence()]);
    let spell = in_hand(&e, P1, silence()).unwrap();
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            spell,
            ZoneLocation::Graveyard(P1),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    pass_until(&mut e, |e| {
        !stack_is_empty(e) || e.state().turn.active == P1
    });
    let trigger = e.state().zones.list(ZoneLocation::Stack)[0];
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    kit::settle(&mut e);
    assert!(e.journal().entries().iter().any(|entry| matches!(entry.event,baylee_engine::event::GameEvent::StackObjectDidNotResolve {object} if object == trigger)));
}
