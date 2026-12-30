use super::*;
use baylee_cards::decks::{DevZone, apply_room_setup, deal_named, from_lines, preset_for};
use baylee_core::preset::{RoomSetup, SeatController};
use baylee_gamehost::Session;

fn opening(seed: u64) -> Session {
    let deck = from_lines("woods", &["40 Forest".into()], &[], &[]).unwrap();
    let mut preset = preset_for(seed, &deck, &deck);
    preset.house_rules.starting_player = Some(ME.get());
    for seat in &mut preset.seats {
        seat.controller = SeatController::Open;
    }
    let mut setup = RoomSetup::default();
    setup.modes.five_lands = true;
    apply_room_setup(&mut preset, &setup).unwrap();
    deal_named(&mut preset, "Shiv", DevZone::Plane).unwrap();
    let mut session = Session::new(&preset).unwrap();
    for _ in 0..64 {
        let player = session.pending().asked().unwrap();
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { legal, .. }
                if !legal.granted_actions.is_empty() && player == ME =>
            {
                return session;
            }
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected opening question {other:?}"),
        };
        session.act(player, action).unwrap();
    }
    panic!("no roll offered");
}

fn choose_roll(wake: &Wake) -> Act {
    let roll = wake
        .menu
        .offered()
        .iter()
        .find(|entry| entry.text.contains("Roll the planar die"))
        .unwrap();
    let decision = Decision::from_decide(&serde_json::json!({
        "ask": format!("q{}", wake.menu.question), "pick": [&roll.id]
    }))
    .unwrap();
    wake.menu.resolve(&decision).unwrap().act
}

#[test]
fn the_model_reads_the_plane_and_can_tap_and_roll_in_one_answer() {
    for seed in 0..32 {
        let mut table = opening(seed);
        let (question, view) = table.view_for(ME).unwrap();
        let first = request(view, question, LogTail::default());
        let mut narrator = Narrator::new(&first.context);
        let wake = narrator.wake(&first, &[], None);
        assert!(
            wake.text.contains("Planechase") && wake.text.contains("Shiv"),
            "{}",
            wake.text
        );
        assert!(wake.text.contains("5/5") && wake.text.contains("five basic lands"));
        assert!(wake.text.contains("Roll the planar die for free"));
        let action = choose_roll(&wake).first();
        crate::referee::check(&first.pending, &action).unwrap();
        table.act(ME, action).unwrap();
        let (question, view) = table.view_for(ME).unwrap();
        if !view.stack.is_empty() {
            continue;
        }
        let next = request(view, question, LogTail::default());
        let wake = narrator.wake(&next, &[], None);
        assert!(
            wake.text.contains("Roll the planar die for {1}"),
            "{}",
            wake.text
        );
        let Act::Taps { steps, then } = choose_roll(&wake) else {
            panic!("no taps")
        };
        assert_eq!(steps.len(), 1);
        table.act(ME, tap(&steps[0])).unwrap();
        if let Some(color) = steps[0].color {
            table.act(ME, PlayerAction::ChooseColor(color)).unwrap();
        }
        crate::referee::check(table.pending(), &then).unwrap();
        table.act(ME, then).unwrap();
        return;
    }
    panic!("no blank face");
}
