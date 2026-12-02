#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn gravegouger_exiles_up_to_two_from_single_graveyard_and_returns_when_it_leaves() {
    let mut e = prepared(&[index::GRAVEGOUGER, index::LIGHTNING_BOLT], &[], &[]);
    seed_graveyard(&mut e, P1, 2);
    let gy_cards = kit1::graveyard_of(&e, P1);
    assert_eq!(gy_cards.len(), 2);
    cast_from_hand(&mut e, P0, index::GRAVEGOUGER);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: gy_cards.clone(),
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    for &c in &gy_cards {
        assert_eq!(kit2::zone_of(&e, c), Zone::Exile);
    }
    let gouger = on_battlefield(&e, P0, index::GRAVEGOUGER).unwrap();
    cast_from_hand(&mut e, P0, index::LIGHTNING_BOLT);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![gouger],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    for &c in &gy_cards {
        assert_eq!(kit2::zone_of(&e, c), Zone::Graveyard);
        assert_eq!(kit1::owner_of(&e, c), P1);
    }
}

#[test]
fn gravegouger_leaving_before_etb_resolves_does_not_exile_cards() {
    let mut e = prepared(&[index::GRAVEGOUGER, index::LIGHTNING_BOLT], &[], &[]);
    seed_graveyard(&mut e, P1, 2);
    let gy_cards = kit1::graveyard_of(&e, P1);
    cast_from_hand(&mut e, P0, index::GRAVEGOUGER);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: gy_cards.clone(),
            players: vec![],
        },
    )
    .unwrap();
    let gouger = on_battlefield(&e, P0, index::GRAVEGOUGER).unwrap();
    cast_from_hand(&mut e, P0, index::LIGHTNING_BOLT);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![gouger],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    for &c in &gy_cards {
        assert_eq!(
            kit2::zone_of(&e, c),
            Zone::Exile,
            "if Gravegouger leaves before ETB resolves, LTB returns nothing and ETB exiles forever"
        );
    }
}
