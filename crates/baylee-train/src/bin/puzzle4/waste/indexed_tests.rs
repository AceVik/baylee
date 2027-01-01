//! Isolated payment-window probes. No model or training examples.
use super::super::{TEAMS, authored, timing};
use super::*;
use baylee_train::features4::encode_executed_action4;
use baylee_train::features11::{encode_candidates11, encode_state11};
use serde_json::json;

fn start(board: &[&str], hand: &[&str]) -> Session {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(
        file.as_file_mut(),
        &json!({
            "name": "Indexed tap evidence",
            "life": [20, 20], "hand": hand, "board": [board, []],
            "library": ["Island", "Mountain"], "max_turns": 2
        }),
    )
    .unwrap();
    let (_, preset) = authored::read(file.path()).unwrap();
    let mut game = Session::new(&preset).unwrap();
    game.discard_frames();
    game
}

fn offered(game: &Session) -> (ObjectId, u32) {
    let Pending::Priority { legal, .. } = game.pending() else {
        panic!("expected opening priority");
    };
    let [entry] = legal.abilities.as_slice() else {
        panic!("expected one indexed action");
    };
    *entry
}

fn indexed((source, ability_index): (ObjectId, u32)) -> PlayerAction {
    PlayerAction::ActivateAbility {
        source,
        ability_index,
    }
}

#[test]
fn each_recorded_tap_can_prove_its_own_expiry() {
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        let mut game = start(&[land], &[]);
        let (source, slot) = offered(&game);
        let action = indexed((source, slot));
        assert!(indexed_basic(&game, source, slot));
        let direct = PlayerAction::ActivateManaAbility { source };
        let (pending, view) = game.view_for_with_payment_context(SEAT).unwrap();
        let state = encode_state11(&view, Some(&pending), None, &TEAMS);
        let mut menu = encode_candidates11(&state, &view, &pending);
        let position = |a: &PlayerAction| {
            menu.candidates
                .iter()
                .position(|c| c.action.as_ref() == Some(a))
                .unwrap()
        };
        let i = position(&action);
        let j = position(&direct);
        assert_ne!(i, j);
        for (command, index) in [(&action, i), (&direct, j)] {
            let target = encode_executed_action4(&menu, &pending, command).unwrap();
            assert_eq!(usize::from(target.single_idx), index);
        }
        assert!(timing::exact_tap(&menu, i, &action));
        assert!(timing::exact_tap(&menu, j, &direct));
        assert!(!timing::exact_tap(&menu, i, &direct));
        assert!(!timing::exact_tap(&menu, j, &action));
        menu.candidates[i].ability_idx += 1;
        assert!(!timing::exact_tap(&menu, i, &action));
        menu.candidates[i].ability_idx -= 1;
        menu.candidates[i].group_object_ids.push(source);
        assert!(!timing::exact_tap(&menu, i, &action));
        menu.candidates[i].group_object_ids.clear();
        menu.candidates.push(menu.candidates[i].clone());
        assert!(!timing::exact_tap(&menu, i, &action));

        assert_eq!(
            expired(&mut game, &[action, PlayerAction::PassPriority]),
            Some((1, 1)),
            "{land}"
        );
        let mut other = start(&[land], &[]);
        assert_eq!(
            expired(&mut other, &[direct, PlayerAction::PassPriority]),
            Some((1, 1))
        );
    }
}

#[test]
fn invalid_index_or_missing_pass_never_consumes_the_tap() {
    let mut game = start(&["Forest"], &[]);
    let (source, slot) = offered(&game);
    let before = game.seq();
    for wrong in [slot + 1, baylee_engine::choice::GRANTED_ABILITY, u32::MAX] {
        let action = indexed((source, wrong));
        assert_eq!(
            expired(&mut game, &[action, PlayerAction::PassPriority]),
            None
        );
    }
    let tap = indexed((source, slot));
    assert_eq!(expired(&mut game, std::slice::from_ref(&tap)), None);
    assert_eq!(expired(&mut game, &[tap.clone(), tap]), None);
    assert_eq!(game.seq(), before);
}

#[test]
fn a_grant_disqualifies_even_the_basic_lands_own_index() {
    let mut game = start(&["Forest", "Chromatic Lantern"], &[]);
    let Pending::Priority { legal, .. } = game.pending() else {
        panic!("expected priority");
    };
    let &(source, slot) = legal
        .abilities
        .iter()
        .find(|&&(id, slot)| {
            intrinsic_mana(game.state(), id).is_some()
                && baylee_engine::choice::granted_slot(slot).is_none()
        })
        .unwrap();
    assert!(
        baylee_engine::effects::granted_activated(game.state(), source)
            .next()
            .is_some()
    );
    assert!(!indexed_basic(&game, source, slot));
    let before = game.seq();
    let tap = indexed((source, slot));
    assert_eq!(expired(&mut game, &[tap, PlayerAction::PassPriority]), None);
    assert_eq!(game.seq(), before);
}

#[test]
fn skip_a_real_payment_option_and_a_printed_mana_ability() {
    let mut game = start(&["Forest"], &["Llanowar Elves"]);
    let tap = indexed(offered(&game));
    let Pending::Priority { legal, .. } = game.pending() else {
        panic!("expected priority");
    };
    assert!(!legal.payable.is_empty() || !legal.castable.is_empty());
    assert_eq!(expired(&mut game, &[tap, PlayerAction::PassPriority]), None);
    let mut game = start(&["Sol Ring"], &[]);
    let (source, slot) = offered(&game);
    assert!(!indexed_basic(&game, source, slot));
    assert_eq!(
        expired(
            &mut game,
            &[indexed((source, slot)), PlayerAction::PassPriority]
        ),
        None
    );
}
