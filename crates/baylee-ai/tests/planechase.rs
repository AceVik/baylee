//! Real opening hands, offers and payments on each playable plane.
use baylee_ai::HeuristicAgent;
use baylee_cards::decks::{DevZone, apply_room_setup, deal_named, from_lines, preset_for};
use baylee_cards_pool as _;
use baylee_core::ids::{GrantedActionId, PlayerId};
use baylee_core::preset::{AIProfile, RoomSetup, SeatController};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::Phase;

const ROLL: PlayerAction = PlayerAction::TakeGrantedAction {
    id: GrantedActionId::PLANAR_ROLL,
};
const ME: PlayerId = PlayerId::new(0);

fn game(plane: &str, seed: u64, deck: &str) -> Session {
    let cards = from_lines("test", &[format!("40 {deck}")], &[], &[]).unwrap();
    let mut preset = preset_for(seed, &cards, &cards);
    for seat in &mut preset.seats {
        seat.controller = SeatController::Open;
    }
    preset.house_rules.starting_player = Some(0);
    let mut setup = RoomSetup::default();
    setup.modes.five_lands = true;
    apply_room_setup(&mut preset, &setup).unwrap();
    deal_named(&mut preset, plane, DevZone::Plane).unwrap();
    Session::new(&preset).unwrap()
}

fn main_phase(game: &mut Session, phase: Phase) {
    for _ in 0..64 {
        let seat = game.pending().asked().unwrap();
        let (pending, view) = game.view_for(seat).unwrap();
        if seat == ME
            && view.phase == phase
            && view.stack.is_empty()
            && matches!(pending, Pending::Priority { .. })
        {
            return;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => game.house_action(seat).unwrap(),
        };
        game.act(seat, action).unwrap();
    }
    panic!("main phase not reached");
}

#[test]
fn generation_42_keeps_the_landless_hand_and_rolls_for_a_dragon() {
    let mut table = game("Shiv", 12, "Grizzly Bears");
    let old = HeuristicAgent::new(AIProfile::SHARP.at_generation(41));
    let house = HeuristicAgent::new(AIProfile::SHARP);
    let seat = table.pending().asked().unwrap();
    let (question, view) = table.view_for(seat).unwrap();
    assert_eq!(old.act(&view, &question), PlayerAction::MulliganTake);
    assert_eq!(house.act(&view, &question), PlayerAction::MulliganKeep);
    main_phase(&mut table, Phase::FirstMain);
    let (question, view) = table.view_for(ME).unwrap();
    assert_ne!(old.act(&view, &question), ROLL);
    assert_eq!(house.act(&view, &question), ROLL);
    table.act(ME, ROLL).unwrap();
    let mut academy = game("Academy at Tolaria West", 12, "Grizzly Bears");
    main_phase(&mut academy, Phase::FirstMain);
    let (question, view) = academy.view_for(ME).unwrap();
    assert_ne!(house.act(&view, &question), ROLL);
}

#[test]
fn a_paid_roll_after_a_blank_is_progress_and_the_house_stops_at_two_mana() {
    for seed in 0..64 {
        let mut table = game("Shiv", seed, "Forest");
        main_phase(&mut table, Phase::SecondMain);
        let house = HeuristicAgent::new(AIProfile::SHARP);
        let mut rolls = 0;
        for _ in 0..16 {
            let Some((question, view)) = table.view_for(ME) else {
                break;
            };
            if !view.stack.is_empty() {
                break;
            }
            let action = house.act(&view, &question);
            if action == PlayerAction::PassPriority {
                if rolls == 3 {
                    return;
                }
                break;
            }
            if action == ROLL {
                rolls += 1;
                assert!(rolls <= 3);
            }
            table.act(ME, action).unwrap();
        }
    }
    panic!("no three blank rolls");
}

#[test]
fn the_house_answers_on_every_playable_plane_without_stalling() {
    let mut played = 0;
    for plane in baylee_cards::planes() {
        let name = plane.faces[0].name;
        let mut table = game(name, 7, "Grizzly Bears");
        let players = [
            HeuristicAgent::new(AIProfile::SHARP),
            HeuristicAgent::new(AIProfile::STEADY),
        ];
        for _ in 0..512 {
            let Some(seat) = table.pending().asked() else {
                break;
            };
            let (question, view) = table.view_for(seat).unwrap();
            if view.turn >= 5 {
                break;
            }
            let action = players[usize::from(seat.get())].act(&view, &question);
            table
                .act(seat, action)
                .unwrap_or_else(|why| panic!("{name} {question:?}: {why:?}"));
        }
        assert!(
            table.observe_view(ME).turn >= 5 || matches!(table.pending(), Pending::GameOver(_)),
            "{name}"
        );
        played += 1;
    }
    assert!(played >= 39);
}
