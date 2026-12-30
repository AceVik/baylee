//! The switcher's keys and choices (DESIGN-v8 §2.3, §2.6), without a window.

use super::*;
use crate::keys::Fired;
use baylee_client_core::prefs::Action;

#[test]
fn arrangement_labels_fit() {
    for arrangement in Arrangement::ALL {
        for lang in Lang::ALL {
            let name = arrangement.name().text(lang);
            let width = crate::hud::text_width(name, 1.0, true);
            assert!(
                width <= label_ems(arrangement),
                "{lang:?}: {name} needs {width} em"
            );
        }
    }
}

#[test]
fn mixed_script_width_accounts_for_full_width_and_combining_marks() {
    use crate::hud::text_width;
    let width = |s| text_width(s, 10.0, false);
    assert!((width("カード牌한") - 50.0).abs() < 0.01);
    assert!((width("João") - width("Joa\u{303}o")).abs() < 0.01);
    assert!((width("P2 手札") - width("P2 ") - 20.0).abs() < 0.01);
}

fn table(seats: usize) -> ArrangementFrame {
    ArrangementFrame {
        frame: Some(TableFrame::Wide),
        seats,
        flash: 0.0,
        height: 1028.0,
        compact_pill: false,
        formation: false,
    }
}

fn press(
    actions: &[Action],
    digits: &[u32],
    duel: &mut Duel,
    settings: &mut crate::settings::ClientSettings,
    measured: &mut ArrangementFrame,
) -> bool {
    keys(Fired::of_actions(actions), digits, duel, settings, measured)
}

/// `P` opens the menu on the row in effect and holds the keyboard; `Esc`
/// and `P` again shut it; at two seats there is nothing to open.
#[test]
fn p_opens_the_menu_and_esc_shuts_it() {
    let mut duel = Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let mut measured = table(4);
    assert!(press(
        &[Action::ArrangementMenu],
        &[],
        &mut duel,
        &mut settings,
        &mut measured
    ));
    assert_eq!(duel.arrangement_menu, Some(Arrangement::Ring.index()));
    assert!(
        press(
            &[Action::Confirm],
            &[],
            &mut duel,
            &mut settings,
            &mut measured
        ) || duel.arrangement_menu.is_none(),
        "while it stands, the menu has the keys"
    );
    duel.arrangement_menu = Some(0);
    assert!(press(
        &[Action::FocusNextSeat],
        &[],
        &mut duel,
        &mut settings,
        &mut measured
    ));
    assert_eq!(
        duel.visiting, None,
        "the table hears nothing under the menu"
    );
    press(
        &[Action::Cancel],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(duel.arrangement_menu, None);
    press(
        &[Action::ArrangementMenu],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    press(
        &[Action::ArrangementMenu],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(duel.arrangement_menu, None, "P again shuts it");

    // A duel off a phone has the ring and the free table: the menu opens.
    let mut duel = Duel::default();
    let mut measured = table(2);
    press(
        &[Action::ArrangementMenu],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(
        duel.arrangement_menu,
        Some(0),
        "a duel has the free table too"
    );
    assert!(measured.switchable());
    press(
        &[Action::ArrangementMenu],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    // On a phone a duel has the ring alone: nothing to switch.
    let mut measured = ArrangementFrame {
        frame: Some(TableFrame::Phone),
        ..table(2)
    };
    assert!(!measured.switchable(), "a phone's duel has one arrangement");
    let mut duel = Duel::default();
    assert!(
        !press(
            &[Action::FocusHome],
            &[],
            &mut duel,
            &mut settings,
            &mut measured
        ),
        "with the menu shut, other keys are the table's"
    );
}

/// At a free table the menu's last row is *arrange boards*: the arrows walk
/// to it, and choosing it shuts the menu and starts the arranging, or ends
/// it. At any other table the menu ends at *remember*.
#[test]
fn the_free_table_s_last_menu_row_arranges_its_boards() {
    let mut duel = Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let mut measured = table(4);
    duel.arrangement = Arrangement::Free;
    duel.arrangement_menu = Some(0);
    let walk = |up, duel: &mut Duel, settings: &mut _, measured: &mut _| {
        press(&[up], &[], duel, settings, measured);
    };
    walk(Action::NumberUp, &mut duel, &mut settings, &mut measured);
    assert_eq!(duel.arrangement_menu, Some(ARRANGE_ROW));
    walk(Action::NumberDown, &mut duel, &mut settings, &mut measured);
    assert_eq!(duel.arrangement_menu, Some(0), "round past it");
    duel.arrangement_menu = Some(ARRANGE_ROW);
    press(
        &[Action::Confirm],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(duel.arrangement_menu, None, "the menu shuts");
    assert!(duel.free.arranging, "the boards are in the pointer's hands");
    press_row(&mut duel, &mut settings, &measured, ARRANGE_ROW);
    assert!(!duel.free.arranging, "and back to play");
    duel.arrangement = Arrangement::Ring;
    duel.arrangement_menu = Some(0);
    walk(Action::NumberUp, &mut duel, &mut settings, &mut measured);
    assert_eq!(duel.arrangement_menu, Some(REMEMBER_ROW), "not at a ring");
}

/// `↑↓` walk the rows and come round, the remember row included.
#[test]
fn the_arrows_walk_the_rows_round() {
    let mut duel = Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let mut measured = table(4);
    duel.arrangement_menu = Some(0);
    press(
        &[Action::NumberUp],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(duel.arrangement_menu, Some(REMEMBER_ROW));
    press(
        &[Action::NumberDown],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(duel.arrangement_menu, Some(0));
    press(
        &[Action::CursorDown],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert_eq!(duel.arrangement_menu, Some(1));
}

/// `Shift+P` cycles the offered arrangements only: where the ring is the
/// one offered it changes nothing, and the pill flashes all the same.
#[test]
fn shift_p_cycles_only_what_is_offered_and_flashes() {
    let mut duel = Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let mut measured = table(4);
    let offered = Arrangement::offered_at(4, TableFrame::Wide);
    press(
        &[Action::NextArrangement],
        &[],
        &mut duel,
        &mut settings,
        &mut measured,
    );
    assert!((measured.flash - FLASH_SECS).abs() < f32::EPSILON);
    let now = chosen(&duel, &settings.table, 4);
    assert!(offered.contains(&now), "{now:?} is offered");
    assert_eq!(now, Arrangement::Ring.next_offered(4, TableFrame::Wide));
    for _ in 0..offered.len() - 1 {
        press(
            &[Action::NextArrangement],
            &[],
            &mut duel,
            &mut settings,
            &mut measured,
        );
    }
    assert_eq!(
        chosen(&duel, &settings.table, 4),
        Arrangement::Ring,
        "past the last is the first"
    );
}

/// A digit chooses its row; a greyed row chooses nothing and leaves the
/// menu standing; an offered one shuts it.
#[test]
fn a_digit_chooses_its_row_and_a_greyed_row_nothing() {
    let mut duel = Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let mut measured = table(4);
    let greyed = Arrangement::ALL
        .into_iter()
        .find(|a| a.offered(4, TableFrame::Wide).is_err());
    if let Some(greyed) = greyed {
        duel.arrangement_menu = Some(0);
        let digit = u32::try_from(greyed.index() + 1).expect("one digit");
        press(&[], &[digit], &mut duel, &mut settings, &mut measured);
        assert_eq!(
            duel.arrangement_game, None,
            "{greyed:?} is not offered here"
        );
        assert!(duel.arrangement_menu.is_some(), "the menu stays");
    }
    duel.arrangement_menu = Some(3);
    press(&[], &[1], &mut duel, &mut settings, &mut measured);
    assert_eq!(duel.arrangement_game, Some(Arrangement::Ring));
    assert_eq!(duel.arrangement_menu, None, "chosen: the menu shuts");
}

/// Unticked, a choice is this game's alone; ticked, it is the device's
/// memory for the seat count, and the per-game switch is dropped.
#[test]
fn remember_writes_the_seat_count_s_memory() {
    let mut duel = Duel::default();
    let mut settings = crate::settings::ClientSettings::default();
    let measured = table(5);
    assert!(pick(&mut duel, &mut settings, &measured, Arrangement::Ring));
    assert_eq!(duel.arrangement_game, Some(Arrangement::Ring));
    assert_eq!(settings.table.arrangement_by_seats.get(5), None);
    press_row(&mut duel, &mut settings, &measured, REMEMBER_ROW);
    assert!(duel.arrangement_remember);
    assert_eq!(
        settings.table.arrangement_by_seats.get(5),
        Some(Arrangement::Ring)
    );
    assert_eq!(duel.arrangement_game, None);
    press_row(&mut duel, &mut settings, &measured, REMEMBER_ROW);
    assert_eq!(
        settings.table.arrangement_by_seats.get(5),
        None,
        "unticked: forgotten"
    );
}

/// What is in effect: the game's switch over the per-count memory over the
/// default, and the ring wherever the choice is not offered.
#[test]
fn the_arrangement_in_effect_reads_game_then_count_then_default() {
    let mut duel = Duel::default();
    let mut view = TableView {
        arrangement: Arrangement::Pods,
        ..TableView::default()
    };
    view.arrangement_by_seats
        .set(4, Some(Arrangement::Spotlight));
    assert_eq!(chosen(&duel, &view, 4), Arrangement::Spotlight);
    assert_eq!(chosen(&duel, &view, 5), Arrangement::Pods);
    duel.arrangement_game = Some(Arrangement::UprightRing);
    assert_eq!(chosen(&duel, &view, 4), Arrangement::UprightRing);
    for frame in TableFrame::ALL {
        for seats in 2..=8 {
            let (effective, _) = in_effect(&duel, &view, seats, frame);
            assert!(
                effective.offered(seats, frame).is_ok(),
                "{effective:?} at {seats} on {frame:?}"
            );
        }
    }
    let (at_two, _) = in_effect(&duel, &view, 2, TableFrame::Wide);
    assert_eq!(at_two, Arrangement::Ring, "a duel is a duel");
}

/// The settings' per-count stepper walks *Default* and the built
/// arrangements, round both ways; a duel's row only those a duel takes.
#[test]
fn the_per_count_stepper_walks_default_and_the_built_ones() {
    let built: Vec<Option<Arrangement>> = std::iter::once(None)
        .chain(Arrangement::ALL.into_iter().filter(|a| a.built()).map(Some))
        .collect();
    let duel = [None, Some(Arrangement::Ring), Some(Arrangement::Free)];
    for (seats, cycle) in [(4, built.as_slice()), (2, duel.as_slice())] {
        let mut at = None;
        for want in cycle.iter().cycle().skip(1).take(cycle.len()) {
            at = step_remembered(seats, at, 1);
            assert_eq!(at, *want, "{seats} seats");
        }
        assert_eq!(at, None, "round to the default");
        assert_eq!(
            step_remembered(seats, None, -1),
            *cycle.last().expect("one at least")
        );
    }
}

/// A four-seat duel model at home, under `arrangement`, its board seated.
fn seated_duel(arrangement: Arrangement) -> Duel {
    use baylee_client_core::test_support::{ViewBuilder, statics};
    let mut duel = Duel::default();
    let mut table = statics(0);
    table.seats = (0..4)
        .map(|i| baylee_view::SeatIdentity {
            player: baylee_core::ids::PlayerId::new(i),
            display_name: format!("Seat {i}"),
            is_ai: i != 0,
            away: false,
            team: None,
            guest: false,
        })
        .collect();
    duel.statics = Some(table);
    duel.receive_view(ViewBuilder::new(4).build());
    duel.arrangement = arrangement;
    crate::rebuild_board(&mut duel);
    duel
}

fn parked(duel: &Duel) -> Vec<u8> {
    duel.settled_layout()
        .expect("seated")
        .slots
        .iter()
        .filter(|s| s.parked)
        .map(|s| s.player.get())
        .collect()
}

#[test]
fn regroup_uses_surviving_ids_and_keeps_the_last_duel_for_the_verdict() {
    let mut duel = seated_duel(Arrangement::Ring);
    let lose = |duel: &mut Duel, who: usize| {
        let mut view = duel.view.clone().unwrap();
        view.seats[who].loss = Some(baylee_view::LossCause::Conceded);
        duel.receive_view(view);
        crate::rebuild_board(duel);
    };
    let order = |duel: &Duel| {
        duel.settled_layout()
            .unwrap()
            .slots
            .iter()
            .map(|s| s.player.get())
            .collect::<Vec<_>>()
    };
    lose(&mut duel, 2);
    assert_eq!(order(&duel), [0, 1, 3]);
    assert!(duel.regroup.is_some());
    assert!(!duel.offer_to_watch());
    lose(&mut duel, 0);
    assert_eq!(order(&duel), [1, 3]);
    assert_eq!(duel.view.as_ref().unwrap().seat.get(), 0);
    assert!(duel.offer_to_watch());
    assert_eq!(seat_count(&duel), 2);
    crate::input::menu_click(&mut duel, crate::hud::MenuAction::KeepWatching, false);
    assert!(!duel.watching && duel.stayed_after_loss && !duel.offer_to_watch());
    lose(&mut duel, 3);
    assert_eq!(order(&duel), [1, 3]);
    assert!(!duel.offer_to_watch());
    crate::input::menu_click(&mut duel, crate::hud::MenuAction::LeaveGame, false);
    assert!(duel.leave_asked && !duel.departing);
}

#[test]
fn regroup_keeps_team_sides_and_skips_a_double_elimination_at_game_over() {
    for team in [false, true] {
        let mut duel = seated_duel(Arrangement::Ring);
        if team {
            for p in &mut duel.statics.as_mut().unwrap().seats {
                p.team = Some(p.player.get() % 2);
            }
        }
        let view = duel.view.as_mut().unwrap();
        let count = if team { 1 } else { 3 };
        for seat in &mut view.seats[..count] {
            seat.loss = Some(baylee_view::LossCause::Life);
        }
        crate::rebuild_board(&mut duel);
        assert_eq!(seat_count(&duel), 4);
        assert_eq!(duel.offer_to_watch(), team);
        assert!(duel.regroup.is_none());
    }
}

/// A layout arrangement is seated again whenever the seat of interest
/// moves, whoever moved it — here `navigate_to_player`, which knows nothing
/// of arrangements (v7's note: it does not call `rebuild_board`).
#[test]
fn a_layout_arrangement_follows_the_seat_of_interest_wherever_it_moved() {
    use baylee_core::ids::PlayerId;
    let mut app = App::new();
    app.insert_resource(seated_duel(Arrangement::Spotlight))
        .add_systems(Update, lay_the_interest);
    assert_eq!(
        parked(app.world().resource::<Duel>()),
        vec![1, 3],
        "home: seat 2 across"
    );
    crate::input::navigate_to_player(
        &mut app.world_mut().resource_mut::<Duel>(),
        PlayerId::new(1),
    );
    app.update();
    assert_eq!(
        parked(app.world().resource::<Duel>()),
        vec![2, 3],
        "seat 1 across"
    );
    crate::input::navigate_home(&mut app.world_mut().resource_mut::<Duel>());
    app.update();
    assert_eq!(
        parked(app.world().resource::<Duel>()),
        vec![1, 3],
        "home again"
    );
    // A camera arrangement never re-seats: the visit moves the camera.
    let mut ring = App::new();
    ring.insert_resource(seated_duel(Arrangement::Ring))
        .add_systems(Update, lay_the_interest);
    let before = ring.world().resource::<Duel>().layout.clone();
    crate::input::navigate_to_player(
        &mut ring.world_mut().resource_mut::<Duel>(),
        PlayerId::new(1),
    );
    ring.update();
    assert_eq!(ring.world().resource::<Duel>().layout, before);
    assert_eq!(
        ring.world().resource::<Duel>().camera_visit(),
        Some(PlayerId::new(1))
    );
}

/// Lets `secs` pass on the follow switch's clock and runs its tick, as
/// [`super::follow_after_the_dwell`] does once a frame.
fn follow_wait(duel: &mut crate::Duel, secs: f32) {
    duel.follow_now += secs;
    if let Some(seat) = duel.follow_due() {
        duel.follow_show(seat);
    }
}

#[test]
fn follow_still_reaches_a_parked_team_with_two_survivors() {
    use baylee_core::ids::PlayerId;

    for arrangement in [Arrangement::Spotlight, Arrangement::FocusRing] {
        for teams in [false, true] {
            let mut duel = seated_duel(arrangement);
            if teams {
                for (seat, team) in duel
                    .statics
                    .as_mut()
                    .unwrap()
                    .seats
                    .iter_mut()
                    .zip([0, 0, 1, 2])
                {
                    seat.team = Some(team);
                }
            }
            let mut view = duel.view.clone().unwrap();
            for seat in &mut view.seats[..2] {
                seat.loss = Some(baylee_view::LossCause::Life);
            }
            view.active = PlayerId::new(2);
            view.awaiting = Some(view.active);
            duel.receive_view(view.clone());
            crate::rebuild_board(&mut duel);
            crate::input::menu_click(&mut duel, crate::hud::MenuAction::KeepWatching, false);
            assert!(duel.stayed_after_loss);
            assert_eq!(parked(&duel).contains(&3), teams);

            duel.follow = true;
            let next = PlayerId::new(3);
            view.active = next;
            view.awaiting = Some(next);
            duel.receive_view(view);
            follow_wait(&mut duel, 1.1);
            assert_eq!(duel.visiting, teams.then_some(next));
            crate::rebuild_board(&mut duel);
            assert!(duel.settled_layout().unwrap().shown(next).is_some());
        }
    }
}

/// *Tisch folgt dem Zug*: off, another player's turn shows nothing; on, it
/// shows the active seat once its turn has lasted [`crate::FOLLOW_DWELL`] —
/// held while a decision of mine is open, shown once it is answered — and
/// my own turn brings the table home at once.
#[test]
fn the_follow_switch_shows_the_active_seat_and_waits_out_my_question() {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::PlayerId;
    use baylee_engine::choice::Pending;
    let turn = |active: u8, awaiting: Option<u8>| {
        let mut view = ViewBuilder::new(4).with_awaiting(awaiting).build();
        view.active = PlayerId::new(active);
        view
    };
    let mut duel = seated_duel(Arrangement::Spotlight);
    duel.receive_view(turn(1, Some(1)));
    follow_wait(&mut duel, 2.0);
    assert_eq!(duel.visiting, None, "off: nothing moves");

    let mut duel = seated_duel(Arrangement::Spotlight);
    duel.follow = true;
    duel.receive_view(turn(1, Some(1)));
    follow_wait(&mut duel, 0.5);
    assert_eq!(duel.visiting, None, "not before the dwell");
    follow_wait(&mut duel, 0.6);
    assert_eq!(duel.visiting, Some(PlayerId::new(1)), "a turn that lasts");
    assert!(
        duel.follow_settling,
        "a Space now is dropped until it settles"
    );
    duel.receive_view(turn(2, Some(0)));
    duel.receive_choice(Pending::ChooseTargets {
        player: PlayerId::new(0),
        options: vec![],
        player_options: vec![],
        min: 0,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    });
    follow_wait(&mut duel, 3.0);
    assert_eq!(
        duel.visiting,
        Some(PlayerId::new(1)),
        "my decision holds the table"
    );
    assert_eq!(duel.follow_pending, Some(PlayerId::new(2)));
    duel.receive_choice(Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::default(),
    });
    follow_wait(&mut duel, 0.0);
    assert_eq!(duel.visiting, Some(PlayerId::new(2)), "shown once answered");
    duel.receive_view(turn(0, Some(0)));
    assert_eq!(duel.visiting, None, "my turn is home at once");
}

/// The owner's dwell (08.10.) on the stream a networked seat is really
/// sent: the house answers inside the engine, so every view of another
/// seat's turn already awaits me with a bare priority grant. Five house
/// turns in two seconds move the camera at most once, to the seat that
/// kept the turn, and only after it has lasted a second. The fix before
/// this one moved five times (it showed every turn as it began).
#[test]
fn quick_house_turns_move_the_camera_at_most_once() {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::PlayerId;
    use baylee_engine::choice::Pending;
    let turn = |active: u8| {
        let mut view = ViewBuilder::new(6).with_awaiting(Some(0)).build();
        view.active = PlayerId::new(active);
        view
    };
    let grant = || Pending::Priority {
        player: PlayerId::new(0),
        legal: Box::default(),
    };
    let mut duel = seated_duel(Arrangement::Ring);
    duel.follow = true;
    duel.receive_view(turn(0));
    duel.receive_choice(grant());
    let mut moves = Vec::new();
    let mut was = duel.visiting;
    let mut look = |duel: &crate::Duel, moves: &mut Vec<_>| {
        if duel.visiting != was {
            moves.push(duel.visiting);
            was = duel.visiting;
        }
    };
    for active in 1..=5 {
        duel.receive_view(turn(active));
        duel.receive_choice(grant());
        look(&duel, &mut moves);
        follow_wait(&mut duel, 0.4);
        look(&duel, &mut moves);
    }
    assert!(moves.is_empty(), "no turn lasted a second: {moves:?}");
    follow_wait(&mut duel, 0.7);
    look(&duel, &mut moves);
    assert_eq!(moves, vec![Some(PlayerId::new(5))], "the seat that kept it");
    // A bare grant is not a decision; something on the stack would be.
    duel.receive_view(turn(1));
    duel.receive_choice(grant());
    follow_wait(&mut duel, 1.1);
    assert_eq!(duel.visiting, Some(PlayerId::new(1)), "a turn that lasts");
}

/// The owner's tear, run in the client: a chip press on a Spotlight table
/// starts it, its stages come in order (split, swing, dock, settle) as the
/// layout the cards glide to, the new seat drawn only once its piece is, it is over in about a second, and it ends on
/// exactly the instant layout. Under reduced motion it is the cut.
#[test]
fn a_change_of_seat_tears_the_table_and_docks_on_the_instant_layout() {
    use baylee_client_core::layout::transition::Phase;
    use baylee_core::ids::PlayerId;
    for still in [false, true] {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .insert_resource(seated_duel(Arrangement::Spotlight))
            .add_systems(Update, (lay_the_interest, run_the_tear).chain());
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .reduce_motion = still;
        let instant = {
            let mut duel = seated_duel(Arrangement::Spotlight);
            duel.visiting = Some(PlayerId::new(1));
            crate::rebuild_board(&mut duel);
            duel.layout.expect("seated")
        };
        crate::input::navigate_to_player(
            &mut app.world_mut().resource_mut::<Duel>(),
            PlayerId::new(1),
        );
        let step = std::time::Duration::from_secs_f32(1.0 / 60.0);
        let mut phases = Vec::new();
        let mut frames = 0;
        loop {
            app.world_mut().resource_mut::<Time>().advance_by(step);
            app.update();
            frames += 1;
            let duel = app.world().resource::<Duel>();
            let Some(tear) = duel.tear.as_ref() else {
                break;
            };
            if phases.last() != Some(&tear.phase()) {
                phases.push(tear.phase());
            }
            assert_eq!(tear.to(), &instant, "the tear ends where the cut would");
            if matches!(tear.phase(), Phase::Split | Phase::Swing | Phase::Dock) {
                assert_ne!(
                    duel.layout.as_ref(),
                    Some(&instant),
                    "a stage the cards glide to"
                );
            }
            let across = duel
                .layout
                .as_ref()
                .and_then(|l| l.slot(PlayerId::new(1)))
                .is_some_and(|s| !s.parked);
            assert_eq!(
                across,
                tear.plan
                    .pose(
                        baylee_client_core::layout::transition::Piece::Arriving,
                        tear.t
                    )
                    .shown,
                "the new seat comes up once the old one has gone, not before"
            );
            assert!(frames < 120, "the tear never ended");
        }
        let duel = app.world().resource::<Duel>();
        assert_eq!(
            duel.layout.as_ref(),
            Some(&instant),
            "docked on the instant layout"
        );
        if still {
            assert!(phases.is_empty(), "reduced motion is the cut");
            assert_eq!(frames, 1);
        } else {
            assert_eq!(
                phases,
                vec![Phase::Split, Phase::Swing, Phase::Dock, Phase::Settle],
                "every stage, in order"
            );
            assert!(
                (50..=66).contains(&frames),
                "about a second: {frames} frames"
            );
        }
    }
}

/// The follow switch is on unless a player turned it off (the owner,
/// 07.10.2026): a device with default settings, an opponent's turn
/// beginning, and that seat is the seat of interest — red while it was off
/// by default; turned off, nothing moves.
#[test]
fn by_default_the_table_follows_the_turn() {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::PlayerId;
    for on in [true, false] {
        let mut app = App::new();
        let mut settings = crate::settings::ClientSettings::default();
        if !on {
            settings.table.follow = false;
        }
        app.init_resource::<Time>()
            .init_resource::<ArrangementFrame>()
            .insert_resource(settings)
            .insert_resource(seated_duel(Arrangement::Spotlight))
            .add_systems(Update, choose);
        app.update();
        let mut view = ViewBuilder::new(4).with_awaiting(Some(1)).build();
        view.active = PlayerId::new(1);
        app.world_mut().resource_mut::<Duel>().receive_view(view);
        follow_wait(&mut app.world_mut().resource_mut::<Duel>(), 1.1);
        let visiting = app.world().resource::<Duel>().visiting;
        if on {
            assert_eq!(
                visiting,
                Some(PlayerId::new(1)),
                "the opponent's turn is shown"
            );
        } else {
            assert_eq!(visiting, None, "off: nothing moves");
        }
    }
}

/// A table nobody touches is not written by the arrangement's chooser: the
/// duel stays unchanged from one frame to the next. Red while the menu's
/// request was taken through the `ResMut` every frame.
#[test]
fn a_table_at_rest_is_not_written_by_the_chooser() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ArrangementFrame>()
        .insert_resource(crate::settings::ClientSettings::default())
        .insert_resource(seated_duel(Arrangement::Ring))
        .add_systems(Update, choose);
    app.update();
    app.update();
    let tick = app.world().read_change_tick();
    app.update();
    let duel = app.world().resource_ref::<Duel>();
    assert!(
        !duel
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick()),
        "the chooser wrote the duel at rest"
    );
}

/// With no tear under way the tear's runner writes nothing. Red while it
/// borrowed `duel.tear` mutably before asking.
#[test]
fn no_tear_no_write() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(seated_duel(Arrangement::Ring))
        .add_systems(Update, run_the_tear);
    app.update();
    let tick = app.world().read_change_tick();
    app.update();
    let duel = app.world().resource_ref::<Duel>();
    assert!(
        !duel
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick()),
        "the tear's runner wrote the duel with no tear"
    );
}

/// With no card hovered the rows' follower writes nothing. Red while it
/// destructured the duel through `DerefMut` every frame.
#[test]
fn rows_that_follow_nothing_leave_the_duel_unchanged() {
    let mut app = App::new();
    app.insert_resource(seated_duel(Arrangement::Ring))
        .add_systems(Update, crate::rowbar::follow_the_rows);
    app.update();
    let tick = app.world().read_change_tick();
    app.update();
    let duel = app.world().resource_ref::<Duel>();
    assert!(
        !duel
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick()),
        "the rows' follower wrote the duel at rest"
    );
}

/// The Turntable's change of seat of interest is two slides, not a tear
/// (DESIGN-v8 §1 row 3): every seat stands on the felt, so the cards glide
/// straight to the instant layout — the side mat brought across at the
/// duel's size, the one across to its flank at the side mats'. Red while
/// every layout arrangement tore.
#[test]
fn a_turntable_change_slides_to_the_instant_layout_without_a_tear() {
    use baylee_core::ids::PlayerId;
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<crate::prefs::Prefs>()
        .insert_resource(seated_duel(Arrangement::Turntable))
        .add_systems(Update, (lay_the_interest, run_the_tear).chain());
    let instant = {
        let mut duel = seated_duel(Arrangement::Turntable);
        duel.visiting = Some(PlayerId::new(1));
        crate::rebuild_board(&mut duel);
        duel.layout.expect("seated")
    };
    let before = app
        .world()
        .resource::<Duel>()
        .layout
        .as_ref()
        .and_then(|l| l.slot(PlayerId::new(1)).copied())
        .expect("seat 1");
    assert!(before.scale < 1.0, "seat 1 starts on a flank");
    crate::input::navigate_to_player(
        &mut app.world_mut().resource_mut::<Duel>(),
        PlayerId::new(1),
    );
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
    app.update();
    let duel = app.world().resource::<Duel>();
    assert!(duel.tear.is_none(), "no tear");
    assert_eq!(duel.layout.as_ref(), Some(&instant), "the instant layout");
    let across = instant.slot(PlayerId::new(1)).expect("seat 1");
    assert!(
        (across.scale - 1.0).abs() < 1e-6,
        "brought across at the duel's size"
    );
}

/// The Focus ring's peeks (DESIGN-v8 §1 row 8): at home on four seats the
/// pair is me and seat 2, seat 1 peeks from the left column and seat 3
/// from the right; brought across, seat 1 leaves its peek and seat 2 takes
/// one. Another arrangement has no peeks. The camera frames the table
/// between the two columns, whose width is the window's alone (invariant
/// 5's one declared exception: constant against the game).
#[test]
fn the_focus_ring_peeks_beside_the_pair_and_frames_the_table_between() {
    use crate::hud::peeks::{column_width, columns};
    use baylee_core::ids::PlayerId;
    let ids = |list: &[crate::hud::peeks::PeekFacts]| -> Vec<u8> {
        list.iter().map(|f| f.player.get()).collect()
    };
    let mut duel = seated_duel(Arrangement::FocusRing);
    let (left, right) = columns(&duel, Lang::En);
    assert_eq!((ids(&left), ids(&right)), (vec![1], vec![3]));
    crate::input::navigate_to_player(&mut duel, PlayerId::new(1));
    crate::rebuild_board(&mut duel);
    let (left, right) = columns(&duel, Lang::En);
    assert_eq!((ids(&left), ids(&right)), (vec![], vec![2, 3]));
    let spotlight = seated_duel(Arrangement::Spotlight);
    assert_eq!(columns(&spotlight, Lang::En), (vec![], vec![]), "no peeks");

    for window in [Vec2::new(1708.0, 1028.0), Vec2::new(1000.0, 760.0)] {
        let frame = TableFrame::of(window.x, window.y);
        let canvas = crate::table::Canvas::for_table(window, Arrangement::FocusRing);
        assert!((canvas.left - column_width(frame)).abs() < 1e-6);
        assert!((canvas.right - column_width(frame)).abs() < 1e-6);
        let plain = crate::table::Canvas::for_table(window, Arrangement::Spotlight);
        assert!(plain.left.abs() < 1e-6 && plain.right.abs() < 1e-6);
        assert!(
            canvas.aspect() < plain.aspect(),
            "the table framed between them"
        );
    }
}

/// A peek shows its parked board as chips (WA9): seat 1's thirty Soldiers
/// are one chip on its peek, counted; a chip stands for the pile's
/// representative, which a press answers with as the card on the table.
#[test]
fn a_peek_shows_its_parked_board_as_chips() {
    use baylee_client_core::test_support::{ViewBuilder, token};
    let mut duel = seated_duel(Arrangement::FocusRing);
    let soldiers: Vec<_> = (0..30)
        .map(|i| token(500 + i, 1, "Soldier", 1, 1))
        .collect();
    duel.receive_view(ViewBuilder::new(4).with_battlefield(1, soldiers).build());
    crate::rebuild_board(&mut duel);
    let (left, _) = crate::hud::peeks::columns(&duel, Lang::En);
    let seat_one = left.first().expect("seat 1 peeks from the left");
    let chip = seat_one.chips.chips.first().expect("a chip");
    assert_eq!(chip.count, 30, "thirty tokens, one chip");
    assert!(
        (500..530).contains(&chip.object.slot()),
        "the pile's representative: {:?}",
        chip.object
    );
}

/// The hand's drawer on a phone (DESIGN-v8 WA11): shut by default, the
/// actions bar and the hand zone stand the cards' height lower and the
/// table's canvas reaches down to the bar; `I` opens it in 0.25–0.3 s, back
/// to where they stood; reduced motion is the cut; a desktop window has no
/// drawer and nothing is written; and while the table is still being
/// prepared under its cover the drawer stands open (the entrance shows the
/// screen as it is first played). Red before the drawer: the zone stood
/// where it stands open, always.
#[test]
fn the_hand_slides_down_on_a_phone_and_up_on_its_key() {
    use crate::hud::hand_drawer::{drop_at, slide_the_hand};
    use crate::hud::{HAND_ZONE_H, LEDGE_H, LedgeShelf};
    let run_in = |phase: DuelPhase, width: f32, height: f32, still: bool| {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .insert_resource(State::new(phase))
            .insert_resource(seated_duel(Arrangement::Ring))
            .add_systems(Update, slide_the_hand);
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .reduce_motion = still;
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(width as u32, height as u32),
            ..default()
        });
        // The actions bar as the HUD stands it, and a dialog pinned top and
        // bottom beside it, which does not ride.
        let hud = app.world_mut().spawn(crate::hud::HudRoot).id();
        let shelf = app
            .world_mut()
            .spawn((
                LedgeShelf,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(HAND_ZONE_H - LEDGE_H),
                    ..default()
                },
                UiTransform::default(),
                ChildOf(hud),
            ))
            .id();
        let dialog = app
            .world_mut()
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(60.0),
                    bottom: px(HAND_ZONE_H),
                    ..default()
                },
                UiTransform::default(),
                ChildOf(hud),
            ))
            .id();
        let step = std::time::Duration::from_secs_f32(1.0 / 60.0);
        let dropped = |app: &App| match app
            .world()
            .get::<UiTransform>(shelf)
            .map(|t| t.translation.y)
        {
            Some(Val::Px(y)) => y,
            _ => 0.0,
        };
        for _ in 0..30 {
            app.world_mut().resource_mut::<Time>().advance_by(step);
            app.update();
        }
        let shut = dropped(&app);
        assert_eq!(
            app.world()
                .get::<UiTransform>(dialog)
                .map(|t| t.translation.y),
            Some(Val::Px(0.0)),
            "a dialog pinned top and bottom stays"
        );
        app.world_mut().resource_mut::<Duel>().toggle_hand_drawer();
        let mut frames = 0;
        loop {
            app.world_mut().resource_mut::<Time>().advance_by(step);
            app.update();
            frames += 1;
            if dropped(&app).abs() < 1e-3 || frames > 60 {
                break;
            }
        }
        (shut, frames)
    };
    let run = |width, height, still| run_in(DuelPhase::Playing, width, height, still);
    let (shut, frames) = run(844.0, 390.0, false);
    assert!(
        (shut - (HAND_ZONE_H - LEDGE_H - crate::hud::hand_drawer::PEEK)).abs() < 1e-3,
        "peeking: lower by all but the upper half of the cards, {shut}"
    );
    assert!((15..=19).contains(&frames), "opened in {frames} frames");
    assert!((drop_at(1.0, 0.0)).abs() < 1e-6);
    let (_, frames) = run(844.0, 390.0, true);
    assert_eq!(frames, 1, "reduced motion: the cut");
    let (desk, _) = run(1708.0, 1028.0, false);
    assert!(desk.abs() < 1e-6, "no drawer off a phone");
    let (opening, _) = run_in(DuelPhase::Opening, 844.0, 390.0, false);
    assert!(
        opening.abs() < 1e-6,
        "open while the table is being prepared"
    );

    let phone = crate::table::Canvas::hud(Vec2::new(844.0, 390.0));
    assert!((phone.with_drawer(false, 0.0).bottom - LEDGE_H).abs() < 1e-6);
    assert!((phone.with_drawer(true, 0.0).bottom - HAND_ZONE_H).abs() < 1e-6);
    let desk = crate::table::Canvas::hud(Vec2::new(1708.0, 1028.0));
    assert!((desk.with_drawer(false, 0.0).bottom - HAND_ZONE_H).abs() < 1e-6);
}

/// A replay rebuilds the retained hand as its views arrive. Even with the
/// hand folded, each replacement starts with Bevy's default open transform;
/// the production placement must reach it in that same frame, before layout.
#[test]
fn a_rebuilt_replay_hand_never_flashes_open() {
    use baylee_client_core::replay::{Perspective, Perspectives, Speed, Verify};
    use baylee_core::ids::PlayerId;

    use crate::hud::HandScroll;
    use crate::hud::hand_drawer::{drop_at, register};
    use crate::hud::replay_bar::BarUi;
    use crate::replay::{Origin, ReplayStatus};

    fn rebuild_hand(mut commands: Commands, old: Query<Entity, With<HandScroll>>) {
        for entity in &old {
            commands.entity(entity).despawn();
        }
        commands.spawn((
            HandScroll,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                ..default()
            },
            UiTransform::default(),
        ));
    }

    let perspective = Perspective::Seat(PlayerId::new(0));
    let status = ReplayStatus {
        header: None,
        step: 0,
        steps: 10,
        playing: true,
        speed: Speed::One,
        timeline: None,
        stop: None,
        check: None,
        perspective,
        offers: Perspectives {
            seat: true,
            public: true,
            all_hands: true,
        },
        verify: Verify::Stop,
        loading: None,
        problem: None,
        origin: Origin::default(),
        seats: Vec::new(),
    };
    let mut duel = seated_duel(Arrangement::Ring);
    duel.replay = Some(status);
    duel.hand_shown = 0.0;
    duel.hand_drawn_open = false;

    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<crate::prefs::Prefs>()
        .insert_resource(State::new(DuelPhase::Playing))
        .insert_resource(BarUi {
            hand: Some((perspective, false)),
            picker: false,
            ..BarUi::default()
        })
        .insert_resource(duel)
        .add_systems(Update, rebuild_hand);
    register(&mut app);
    app.world_mut().spawn(Window {
        resolution: bevy::window::WindowResolution::new(1280, 693),
        ..default()
    });

    for seq in 0..4 {
        let mut view = app
            .world()
            .resource::<Duel>()
            .view
            .clone()
            .expect("the fixture has a view");
        view.seq = seq;
        app.world_mut().resource_mut::<Duel>().receive_view(view);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        app.update();

        let mut hands = app
            .world_mut()
            .query_filtered::<&UiTransform, With<HandScroll>>();
        let transform = hands.single(app.world()).expect("one rebuilt hand");
        assert_eq!(
            transform.translation.y,
            Val::Px(drop_at(0.0, 0.0)),
            "the rebuilt hand opened for a frame at view {seq}"
        );
        assert_eq!(app.world().resource::<Duel>().hand_shown, 0.0);
    }
}

/// The table's controls that stand over the settings' root (the pill at
/// `G_SWITCHER`, the peeks, a phone's hand tab) stand down while the
/// settings cover the table (`lobby::table_settings`), and stand again once
/// they are put away: a press through them would answer the question
/// standing under the screen.
#[test]
fn the_raised_controls_stand_down_under_the_settings() {
    use crate::hud::hand_drawer::{HandTab, HandTabRevision, sync_hand_tab};
    use crate::hud::peeks::{PeekColumn, PeeksRevision, sync_peeks};

    for over in [false, true] {
        // What the lobby tells the table (`lobby::outside`): the settings
        // stand over it, or were put away.
        let outside = crate::outside::OuterKeys {
            settings_over_table: over,
            ..Default::default()
        };
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .insert_state(DuelPhase::Playing)
            .insert_resource(seated_duel(Arrangement::FocusRing))
            .insert_resource(table(4))
            .insert_resource(crate::hud::UiFonts::default())
            .init_resource::<SwitcherRevision>()
            .init_resource::<PeeksRevision>()
            .init_resource::<HandTabRevision>()
            .insert_resource(outside)
            .add_systems(Update, (sync_switcher, sync_peeks, sync_hand_tab));
        // A phone held sideways for the hand tab (`TableFrame::of`: under
        // 500 tall); the switcher reads the frame the arrangement measured
        // (a wide one), which is what stands its pill.
        let mut window = Window::default();
        window.resolution.set(844.0, 390.0);
        app.world_mut().spawn(window);
        app.update();
        let pills = app
            .world_mut()
            .query_filtered::<(), With<ArrangementPill>>()
            .iter(app.world())
            .count();
        let peeks = app
            .world_mut()
            .query_filtered::<(), With<PeekColumn>>()
            .iter(app.world())
            .count();
        let tabs = app
            .world_mut()
            .query_filtered::<(), With<HandTab>>()
            .iter(app.world())
            .count();
        if over {
            assert_eq!(
                (pills, peeks, tabs),
                (0, 0, 0),
                "standing over the settings"
            );
        } else {
            assert!(
                pills > 0 && peeks > 0 && tabs > 0,
                "the control drew nothing: pill {pills}, peeks {peeks}, tab {tabs}"
            );
        }
    }
}

/// A flyer drifts for as long as it flies, so a table with one on it counts as
/// arrived, and `Space` is a press again.
#[test]
fn a_flyer_s_drift_does_not_hold_the_confirm_key() {
    use bevy::ecs::system::RunSystemOnce as _;
    let mut world = World::new();
    let mut duel = seated_duel(Arrangement::Spotlight);
    duel.follow_settling = true;
    world.insert_resource(duel);
    world.init_resource::<Time<Real>>();
    world.insert_resource(crate::table::GlideReport {
        moving: 3,
        grounded: 0,
        settled_frames: 0,
    });
    world.run_system_once(settle_the_follow).unwrap();
    assert!(!world.resource::<Duel>().follow_settling);
}

/// Whatever keeps moving, the key comes back: nothing a table does costs the
/// player `Space` for good.
#[test]
fn nothing_holds_the_confirm_key_for_ever() {
    use bevy::ecs::system::RunSystemOnce as _;
    let start = std::time::Instant::now();
    let mut clock = Time::<Real>::new(start);
    clock.update_with_instant(start);
    let mut world = World::new();
    let mut duel = seated_duel(Arrangement::Spotlight);
    duel.follow_settling = true;
    world.insert_resource(duel);
    world.insert_resource(crate::table::GlideReport {
        moving: 3,
        grounded: 3,
        settled_frames: 0,
    });
    world.insert_resource(clock);
    world.run_system_once(settle_the_follow).unwrap();
    assert!(world.resource::<Duel>().follow_settling, "while it moves");
    world
        .resource_mut::<Time<Real>>()
        .update_with_instant(start + std::time::Duration::from_secs(3));
    world.run_system_once(settle_the_follow).unwrap();
    assert!(!world.resource::<Duel>().follow_settling);
}

/// A pictogram is the table from above, and it has to be one: exactly one
/// board of mine, at the near edge; every board inside the picture; no board
/// on another; and no two arrangements wearing the same picture, which is
/// what the icons in a ring could not promise about themselves.
#[test]
fn every_arrangement_wears_its_own_picture_of_the_table() {
    fn meet(a: &Mat, b: &Mat) -> bool {
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
    }
    for arrangement in Arrangement::ALL {
        let boards = mats(arrangement);
        let mine: Vec<&Mat> = boards.iter().filter(|m| m.4).collect();
        assert_eq!(mine.len(), 1, "{arrangement:?}: one board is mine");
        assert!(
            boards.len() >= 2,
            "{arrangement:?}: a table has an opponent"
        );
        let near = mine[0].1 + mine[0].3;
        for (i, board) in boards.iter().enumerate() {
            let &(x, y, w, h, _) = board;
            assert!(
                x >= 0.0 && y >= 0.0 && w > 0.0 && h > 0.0 && x + w <= 1.0 && y + h <= 1.0,
                "{arrangement:?}: board {i} leaves the picture"
            );
            assert!(
                y + h <= near,
                "{arrangement:?}: board {i} is nearer than mine"
            );
            for other in &boards[i + 1..] {
                assert!(
                    !meet(board, other),
                    "{arrangement:?}: board {i} lies on another"
                );
            }
        }
    }
    for (i, a) in Arrangement::ALL.into_iter().enumerate() {
        for b in Arrangement::ALL.into_iter().skip(i + 1) {
            assert_ne!(mats(a), mats(b), "{a:?} and {b:?} wear one picture");
        }
    }
}

/// The menu grows out of the pill's corner and then lies still: its first
/// frame is small with the top-left corner held, a panel redrawn in the
/// middle of the arrival carries on and does not start again, the end is the
/// identity exactly, nothing is written after it, and a menu opened again
/// arrives again.
#[test]
fn the_menu_arrives_from_its_corner_and_then_rests() {
    use std::time::Duration;
    fn frame(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
    }
    fn open(app: &mut App) -> Entity {
        app.world_mut().spawn((Node::default(), FromThePill)).id()
    }
    fn pose(app: &App, panel: Entity) -> UiTransform {
        *app.world().get::<UiTransform>(panel).expect("a transform")
    }

    let mut app = App::new();
    app.init_resource::<Time>()
        .add_systems(Update, pop_the_menu);
    let panel = open(&mut app);
    frame(&mut app);
    let first = pose(&app, panel);
    assert!(
        first.scale.x >= motion::ZOOM_FROM && first.scale.x < 0.95,
        "the first frame is small: {first:?}"
    );
    assert_eq!(first.translation, motion::from_top_left(first.scale.x));

    // An arrow key redraws the menu: the old panel goes, a new one stands.
    frame(&mut app);
    app.world_mut().entity_mut(panel).despawn();
    let panel = open(&mut app);
    frame(&mut app);
    assert!(
        pose(&app, panel).scale.x > first.scale.x,
        "a redrawn panel started the arrival again"
    );

    for _ in 0..20 {
        frame(&mut app);
    }
    assert_eq!(pose(&app, panel), UiTransform::default(), "arrived");
    let tick = app.world().read_change_tick();
    frame(&mut app);
    let at_rest = app
        .world()
        .entity(panel)
        .get_ref::<UiTransform>()
        .expect("a transform");
    assert!(
        !at_rest
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick()),
        "the arrival wrote a menu at rest"
    );

    // Shut for a frame, then opened again.
    app.world_mut().entity_mut(panel).despawn();
    frame(&mut app);
    let panel = open(&mut app);
    frame(&mut app);
    assert!(
        pose(&app, panel).scale.x < 0.95,
        "a second opening arrives too"
    );
}
