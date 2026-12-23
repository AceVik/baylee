use super::{Journey, neighbour, passes_left};
use baylee_cards::draft::{DraftAction, DraftPhase, DraftRoom, DraftSource, DraftTable, DraftView};
use baylee_draft::Draft;

fn pod(seats: usize) -> Draft {
    let mut bots = vec![true; seats];
    bots[0] = false;
    Draft::new(&DraftSource::Baylee { set: None }, bots, 11).unwrap()
}

fn table(id: &str, view: DraftView) -> DraftTable {
    DraftTable {
        room: serde_json::from_value::<DraftRoom>(serde_json::json!({
            "id": id, "name": "Pod", "seats": view.seats, "players": vec!["x"; view.seats]
        }))
        .unwrap(),
        host: true,
        view: Some(view),
        game_id: None,
        seconds_left: None,
        round: 1,
        rounds: 1,
        opponent: None,
        waiting: false,
        done: false,
    }
}

fn pick(draft: &mut Draft, journey: &mut Journey, index: usize) {
    let view = draft.view(0).unwrap();
    journey.sent(&view, view.pack[index]);
    draft
        .act(
            0,
            DraftAction::Pick {
                round: view.round,
                pick: view.pick,
                index,
            },
        )
        .unwrap();
}

#[test]
fn an_own_pick_and_one_the_clock_took_are_told_apart() {
    let mut draft = pod(4);
    let mut journey = Journey::default();
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    assert_eq!(journey.last(), None);

    let wanted = draft.view(0).unwrap().pack[3];
    pick(&mut draft, &mut journey, 3);
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    let last = journey.last().unwrap();
    assert_eq!((last.card, last.house), (wanted, false));

    draft.timeout();
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    assert!(journey.last().unwrap().house);
    assert!(journey.away().is_empty(), "the player was looking");

    // The next own pick takes the sentence back.
    pick(&mut draft, &mut journey, 0);
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    assert!(!journey.last().unwrap().house);
}

/// The pick arrived and only its answer was lost: it is still the player's.
#[test]
fn picks_missed_on_a_dead_line_are_named_without_the_own_one() {
    let mut draft = pod(2);
    let mut journey = Journey::default();
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    pick(&mut draft, &mut journey, 1);
    draft.timeout();
    draft.timeout();
    let view = draft.view(0).unwrap();
    journey.read(&table("a", view.clone()), None, true);
    assert_eq!(journey.away(), &view.pool[1..]);
    journey.dismiss();
    assert!(journey.away().is_empty());
    // The same reading again brings nothing back.
    journey.read(&table("a", view), None, true);
    assert!(journey.away().is_empty());
}

#[test]
fn a_refused_pick_is_not_taken_for_the_players() {
    let mut draft = pod(2);
    let mut journey = Journey::default();
    let view = draft.view(0).unwrap();
    journey.read(&table("a", view.clone()), None, true);
    journey.sent(&view, view.pack[0]);
    journey.refused();
    draft.timeout();
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    assert!(journey.last().unwrap().house);
}

#[test]
fn a_new_start_knows_what_an_earlier_one_had_seen() {
    let mut draft = pod(2);
    for _ in 0..5 {
        draft.timeout();
    }
    let view = draft.view(0).unwrap();
    let mut journey = Journey::default();
    journey.read(&table("a", view.clone()), Some(3), true);
    assert_eq!(journey.away(), &view.pool[3..]);
    assert_eq!(journey.seen(), Some(("a", 5)));
    // Without a record nothing is claimed about picks nobody saw.
    let mut journey = Journey::default();
    journey.read(&table("a", view.clone()), None, true);
    assert!(journey.away().is_empty());
    assert_eq!(journey.last().unwrap().card, view.pool[4]);
    // A record that cannot be this pool's does no harm.
    let mut journey = Journey::default();
    journey.read(&table("a", view), Some(99), true);
    assert!(journey.away().is_empty());
}

/// The arrow and the name on the page agree with where the packs really go.
#[test]
fn the_neighbour_is_who_gets_the_pack() {
    for seats in [2, 4, 6, 8] {
        for round in 1..=3_u8 {
            let mut draft =
                Draft::new(&DraftSource::Baylee { set: None }, vec![false; seats], 5).unwrap();
            while draft.view(0).unwrap().round < round {
                draft.timeout();
            }
            let views: Vec<_> = (0..seats).map(|seat| draft.view(seat).unwrap()).collect();
            draft.timeout();
            for view in &views {
                let next = neighbour(view).unwrap();
                let passed = draft.view(next).unwrap().pack;
                assert!(
                    passed.len() + 1 == view.pack.len()
                        && passed.iter().all(|card| view.pack.contains(card)),
                    "seat {} of {seats} in pack {round}",
                    view.seat
                );
            }
            assert_eq!(passes_left(round), round != 2);
        }
    }
    let mut draft = pod(2);
    while draft.phase() == DraftPhase::Picking {
        draft.timeout();
    }
    assert_eq!(neighbour(&draft.view(0).unwrap()), None);
}

/// A pick a minute while the player sits at a table or in another part of the
/// lobby: each reading brings one, and every one of them was out of sight.
#[test]
fn every_card_the_house_took_out_of_sight_is_named() {
    let mut draft = pod(2);
    let mut journey = Journey::default();
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    for _ in 0..3 {
        draft.timeout();
        journey.read(&table("a", draft.view(0).unwrap()), None, false);
    }
    let view = draft.view(0).unwrap();
    assert_eq!(journey.away(), &view.pool[..3]);
    // Back on the page a card the clock takes stands where the last pick does.
    draft.timeout();
    journey.read(&table("a", draft.view(0).unwrap()), None, true);
    assert_eq!(journey.away(), &view.pool[..3]);
    assert!(journey.last().unwrap().house);
}
