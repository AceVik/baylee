//! PLANE-DIE: the kit supplies the event.
use super::*;

const POOLS: &str = "f133e42a-2962-4781-b413-ce2127f17c26";

#[test]
fn the_hand_goes_below_the_library_in_order_and_is_refilled() {
    let mut e = game(card_index(POOLS), "Island;Grizzly Bears", "");
    main_phase(&mut e);
    let island = in_hand(&e, P0, island()).unwrap();
    let bear = in_hand(&e, P0, named("Grizzly Bears")).unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    answer(
        &mut e,
        PlayerAction::Arrange {
            piles: vec![vec![bear, island]],
        },
    );
    settle(&mut e);
    assert_eq!(
        &e.state.zones.list(ZoneLocation::Library(P0))[..2],
        &[island, bear]
    );
    assert_eq!(hand(&e, P0), 2);
    leave(&mut e);
}

#[test]
fn revealing_a_single_plane_runs_its_chaos_without_arriving() {
    let (mut e, _) = with_deck(card_index(POOLS), "", "", "Panopticon");
    main_phase(&mut e);
    chaos(&mut e);
    settle(&mut e);
    assert_eq!(hand(&e, P0), 1);
    assert_eq!(e.state.zones.list(ZoneLocation::Command(P0)).len(), 1);
    leave(&mut e);
}

#[test]
fn only_three_are_revealed_and_all_three_trigger_before_the_order_is_chosen() {
    let (mut e, deal) = with_deck(
        card_index(POOLS),
        "",
        "",
        "Shiv;Krosa;Panopticon;Goldmeadow",
    );
    main_phase(&mut e);
    let active = source(&e);
    chaos(&mut e);
    question(&mut e);
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        panic!("{:?}", e.pending())
    };
    let names = ["Goldmeadow", "Panopticon", "Krosa"].map(named);
    assert_eq!(cards.len(), 3);
    for (&id, name) in cards.iter().zip(names) {
        assert_eq!(e.state.object(id).unwrap().card.unwrap().index, name);
        assert!(
            e.state
                .reflexive
                .iter()
                .any(|t| t.source == id && t.controller == P0 && t.abilities.is_some())
        );
    }
    assert_eq!(e.state.zones.list(ZoneLocation::Command(P0)), &[active]);
    let order = [cards[1], cards[2], cards[0]];
    answer(
        &mut e,
        PlayerAction::Arrange {
            piles: vec![order.to_vec()],
        },
    );
    // The top is last. Keep the deal's printing IDs and compare the
    // complete states without exposing the face-down deck.
    let arranged = e.state.planar.take();
    let [shiv, krosa, panopticon, goldmeadow] = deal[..] else {
        unreachable!()
    };
    e.state
        .seed_planes_for_tests(P0, active, vec![goldmeadow, krosa, panopticon, shiv]);
    assert_eq!(arranged, e.state.planar);
    for id in cards {
        assert!(e.state.object(id).is_none());
    }
}
