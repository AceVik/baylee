use super::*;
use baylee_client_core::reconnect::{Retry, Window};
use bevy::window::AppLifecycle;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A host whose link state the test holds the other end of.
///
/// It never actually comes back on its own: `reconnect` counts the dial
/// and leaves the state alone, so the schedule can be watched running out
/// rather than being cut short by a lucky reconnection.
struct FakeHost {
    state: Arc<Mutex<LinkState>>,
    dials: Arc<Mutex<usize>>,
}

impl DuelHost for FakeHost {
    fn poll(&mut self) -> Vec<HostMessage> {
        Vec::new()
    }
    fn submit(&mut self, _: PlayerAction) {}
    fn ready(&mut self) {}
    fn seat(&self) -> PlayerId {
        PlayerId::new(0)
    }
    fn link(&self) -> LinkState {
        *self.state.lock().unwrap()
    }
    fn suspend(&mut self) {
        *self.state.lock().unwrap() = LinkState::Down;
    }
    fn reconnect(&mut self) -> Result<(), String> {
        *self.dials.lock().unwrap() += 1;
        Ok(())
    }
}

/// How many times the app said the table could not be reached.
///
/// Counted by a real reader rather than by inspecting the buffer, which
/// is also what proves the report is deliverable at all.
#[derive(Resource, Default)]
struct Unreachables(usize);

/// Drains the reports the way an embedding shell would.
fn count_unreachable(mut reader: MessageReader<DuelReport>, mut seen: ResMut<Unreachables>) {
    seen.0 += reader
        .read()
        .filter(|r| matches!(r, DuelReport::Unreachable))
        .count();
}

/// An ordinary table. Far longer a window than `Retry::PATIENCE`, so the cap
/// is what turns the wording — which is what every test written before #103
/// was silently assuming.
const ORDINARY: Window = Window::Secs(NonZeroU32::new(60).expect("60 is not zero"));

/// An app with just enough in it to run the one system, seated at `table`.
///
/// The table is stated rather than defaulted because it is an **input** to
/// every claim below: which of the two connection sentences the bar carries
/// depends on the window, and a harness that could not say what window it was
/// at could only ever have tested one table. It reaches `Duel` as a struct
/// field because that is exactly what `HostMessage::Static` does with the
/// payload — stores it, verbatim, deriving nothing — so a literal here
/// supplies what the wire would and there is nothing for a round trip to
/// observe. (#105's third case; it does not need moving.)
fn app_with(state: LinkState, table: Window) -> (App, Arc<Mutex<LinkState>>, Arc<Mutex<usize>>) {
    let link = Arc::new(Mutex::new(state));
    let dials = Arc::new(Mutex::new(0));
    let host = FakeHost {
        state: Arc::clone(&link),
        dials: Arc::clone(&dials),
    };
    let statics = match table {
        // Never told: no payload at all, which is the state a duel is in
        // when its first dial fails before `GameStatic` has landed.
        Window::Unknown => None,
        Window::Forever | Window::Secs(_) => {
            let mut statics = baylee_client_core::test_support::statics(0);
            // The wire's spelling, not the house rules': zero seconds is
            // `None` here by the time it reaches a client.
            statics.reconnect_secs = match table {
                Window::Secs(secs) => Some(secs.get()),
                Window::Unknown | Window::Forever => None,
            };
            // Another player at the table, as at every table these tests
            // were written for: the engine waits for this seat rather than
            // pausing (`a_player_alone_with_the_house_is_told_the_game_is_paused`
            // is the other case).
            statics.seats.push(opponent(false));
            Some(statics)
        }
    };
    let duel = Duel {
        statics,
        ..Duel::default()
    };
    let mut app = App::new();
    app.insert_resource(duel)
        .init_resource::<Reconnect>()
        .insert_resource(Time::<()>::default())
        .insert_resource(InstalledHost(Box::new(host)))
        .add_message::<DuelReport>()
        .init_resource::<Unreachables>()
        .add_systems(
            Update,
            (super::keep_the_table_connected, count_unreachable).chain(),
        );
    (app, link, dials)
}

/// Seat 1, a player or the house AI.
fn opponent(is_ai: bool) -> baylee_view::SeatIdentity {
    baylee_view::SeatIdentity {
        player: PlayerId::new(1),
        display_name: "Mia".to_owned(),
        is_ai,
        away: false,
        team: None,
        guest: false,
    }
}

/// A stale roster cannot confirm either a pause or a handover.
#[test]
fn a_disconnected_player_is_not_promised_a_pause_or_handover() {
    let (mut app, _link, _dials) = app_with(LinkState::Down, ORDINARY);
    advance(&mut app, Retry::PATIENCE + 1.0);
    let note = app.world().resource::<Duel>().link_note.expect("a note");
    assert_eq!(note.phrase, Phrase::LinkLost);
    assert_eq!(note.wait_secs, None);

    let (mut app, _link, _dials) = app_with(LinkState::Down, ORDINARY);
    app.world_mut()
        .resource_mut::<Duel>()
        .statics
        .as_mut()
        .expect("told")
        .seats[1] = opponent(true);
    advance(&mut app, 0.1);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "a hiccup is still a hiccup"
    );
    advance(&mut app, Retry::PATIENCE + 1.0);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost)
    );
}

/// Moves the clock on and runs one frame.
fn advance(app: &mut App, seconds: f32) {
    app.world_mut()
        .resource_mut::<Time<()>>()
        .advance_by(Duration::from_secs_f32(seconds));
    app.update();
}

fn with_lifecycle(app: &mut App, phase: DuelPhase) {
    app.add_message::<AppLifecycle>()
        .add_message::<Sent>()
        .insert_resource(State::new(phase))
        .add_systems(Update, lifecycle::observe.before(keep_the_table_connected))
        .add_systems(Update, flush_outbox.after(keep_the_table_connected));
}

#[test]
fn background_time_costs_no_dials_and_resume_tries_once_immediately() {
    let (mut app, link, dials) = app_with(LinkState::Up, ORDINARY);
    with_lifecycle(&mut app, DuelPhase::Playing);
    app.world_mut().write_message(AppLifecycle::Running);
    advance(&mut app, 0.1);
    assert_eq!(*link.lock().unwrap(), LinkState::Up);
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.curtain_up = true;
        duel.submit(PlayerAction::YesNo(true));
        duel.submit_seat_setting(baylee_view::SeatSetting::RequestHand(PlayerId::new(1)));
        duel.concede_armed = true;
    }
    for event in [
        AppLifecycle::WillSuspend,
        AppLifecycle::Suspended,
        AppLifecycle::WillResume,
    ] {
        app.world_mut().write_message(event);
        advance(&mut app, 240.0);
    }
    assert_eq!(*link.lock().unwrap(), LinkState::Down);
    assert_eq!(*dials.lock().unwrap(), 0);
    let duel = app.world().resource::<Duel>();
    assert!(!duel.concede_armed);
    assert!(duel.outbox.is_empty() && duel.seat_settings_outbox.is_empty());
    assert_eq!(
        duel.link_note.map(|note| note.phrase),
        Some(Phrase::LinkLost)
    );
    app.world_mut().write_message(AppLifecycle::Running);
    advance(&mut app, 0.0);
    assert_eq!(*dials.lock().unwrap(), 1);
    app.world_mut().write_message(AppLifecycle::Running);
    advance(&mut app, 0.0);
    assert_eq!(*dials.lock().unwrap(), 1);
    assert_eq!(app.world().resource::<Unreachables>().0, 0);
    *link.lock().unwrap() = LinkState::Up;
    advance(&mut app, 0.1);
    assert!(app.world().resource::<Duel>().link_note.is_none());
    assert!(app.world().resource::<Messages<Sent>>().is_empty());
}

/// A browser that froze the page and a laptop that slept announce nothing: the
/// frame after them is late, and that is enough to take the table anew.
#[test]
fn a_frame_after_a_long_absence_dials_once_and_says_the_line_was_lost() {
    let (mut app, link, dials) = app_with(LinkState::Up, ORDINARY);
    with_lifecycle(&mut app, DuelPhase::Playing);
    let after = |app: &mut App, secs| {
        crate::passing::later(app.world_mut(), secs);
        advance(app, 0.0);
    };
    after(&mut app, 9.0);
    assert_eq!(*link.lock().unwrap(), LinkState::Up, "a slow frame");
    after(&mut app, 40.0);
    assert_eq!(*dials.lock().unwrap(), 1);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost)
    );
    *link.lock().unwrap() = LinkState::Up;
    after(&mut app, 0.1);
    assert_eq!(*dials.lock().unwrap(), 1);
    assert!(app.world().resource::<Duel>().link_note.is_none());

    // A table in this process has no line to lose.
    let (mut app, _, dials) = app_with(LinkState::Local, ORDINARY);
    with_lifecycle(&mut app, DuelPhase::Playing);
    after(&mut app, 40.0);
    assert_eq!(*dials.lock().unwrap(), 0);
}

#[test]
fn connectivity_loss_drops_both_previously_queued_and_new_input_until_a_view_arrives() {
    let (mut app, link, _) = app_with(LinkState::Down, ORDINARY);
    with_lifecycle(&mut app, DuelPhase::Playing);
    let asks = |app: &mut App| {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.receive_choice(Pending::YesNo {
            player: PlayerId::new(0),
            prompt: baylee_engine::choice::YesNoPrompt::Generic,
            source: None,
        });
    };
    asks(&mut app);
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.curtain_up = true;
        assert!(duel.submit(PlayerAction::YesNo(false)));
    }
    advance(&mut app, 0.1);
    *link.lock().unwrap() = LinkState::Connecting;
    advance(&mut app, 0.1);
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.submit(PlayerAction::YesNo(true));
        duel.submit_seat_setting(baylee_view::SeatSetting::RequestHand(PlayerId::new(1)));
        assert!(duel.outbox.is_empty() && duel.seat_settings_outbox.is_empty());
    }
    *link.lock().unwrap() = LinkState::Up;
    advance(&mut app, 0.1);
    assert!(app.world().resource::<Messages<Sent>>().is_empty());
    asks(&mut app);
    let answers = app
        .world_mut()
        .resource_mut::<Duel>()
        .submit(PlayerAction::YesNo(true));
    assert!(answers, "an answer that never left is not given");
    advance(&mut app, 0.1);
    assert_eq!(app.world().resource::<Messages<Sent>>().len(), 1);
}

#[test]
fn final_result_wins_over_the_socket_closing_in_the_same_frame() {
    let (mut app, _, dials) = app_with(LinkState::Closed(Phrase::WorldWatchUnavailable), ORDINARY);
    app.world_mut().resource_mut::<Duel>().receive_choice(
        baylee_engine::choice::Pending::GameOver(baylee_engine::win::GameResult {
            winner: None,
            reason: baylee_engine::win::EndReason::Draw,
        }),
    );
    advance(&mut app, 0.1);
    assert_eq!(*dials.lock().unwrap(), 0);
    assert_eq!(app.world().resource::<Unreachables>().0, 0);
    assert!(app.world().resource::<Duel>().link_note.is_none());
}

#[test]
fn local_finished_and_terminal_hosts_are_left_alone_on_app_switch() {
    for (state, phase) in [
        (LinkState::Local, DuelPhase::Playing),
        (LinkState::Up, DuelPhase::Finished),
        (LinkState::Refused { table: 99 }, DuelPhase::Opening),
        (
            LinkState::Closed(Phrase::LinkSignInEnded),
            DuelPhase::Playing,
        ),
    ] {
        let (mut app, link, dials) = app_with(state, ORDINARY);
        with_lifecycle(&mut app, phase);
        app.world_mut().write_message(AppLifecycle::Suspended);
        app.world_mut().write_message(AppLifecycle::Running);
        advance(&mut app, 1.0);
        assert_eq!(*link.lock().unwrap(), state);
        assert_eq!(*dials.lock().unwrap(), 0);
    }
}

/// The whole point: nothing outside the client asks for this. A socket
/// that goes away is dialled again on the client's own initiative, which
/// is what `NetworkHost::redial` could always do and what nothing ever
/// called — a dropped connection simply ended the game.
#[test]
fn a_table_that_drops_is_dialled_again_without_anyone_asking() {
    let (mut app, _link, dials) = app_with(LinkState::Down, ORDINARY);

    advance(&mut app, 0.1);
    assert_eq!(*dials.lock().unwrap(), 0, "not instantly");
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "but the player is told at once"
    );

    advance(&mut app, 0.5);
    assert_eq!(*dials.lock().unwrap(), 1, "half a second in");
}

/// A host with no socket must never enter the schedule. An in-process
/// engine cannot be disconnected from, so a client that treated it as a
/// dead link would "reconnect" to it twelve times and then tell a solo
/// player their table was unreachable.
#[test]
fn a_local_host_is_never_dialled() {
    let (mut app, _link, dials) = app_with(LinkState::Local, ORDINARY);
    for _ in 0..40 {
        advance(&mut app, 5.0);
    }
    assert_eq!(*dials.lock().unwrap(), 0);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        None
    );
}

/// A dial in flight is not a reason to dial again or claim a table state.
#[test]
fn a_dial_in_flight_is_left_alone_but_still_counts() {
    let (mut app, _link, dials) = app_with(LinkState::Connecting, ORDINARY);
    advance(&mut app, 0.1);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "a dial that has just gone out is still a hiccup"
    );
    for _ in 0..120 {
        advance(&mut app, 0.5);
    }
    assert_eq!(*dials.lock().unwrap(), 0, "it is already dialling");
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "a long dial still cannot confirm the table's state"
    );
}

/// Connecting and waiting between dials show the same known state.
#[test]
fn the_sentence_does_not_flicker_as_dials_come_and_go() {
    let (mut app, link, _dials) = app_with(LinkState::Down, ORDINARY);
    advance(&mut app, Retry::PATIENCE + 1.0);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "the last view cannot confirm the table's current state"
    );

    for _ in 0..3 {
        *link.lock().unwrap() = LinkState::Connecting;
        advance(&mut app, 0.1);
        assert_eq!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(Phrase::LinkLost),
            "a dial going out took the bar back to the first sentence"
        );
        *link.lock().unwrap() = LinkState::Down;
        advance(&mut app, 0.1);
        assert_eq!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(Phrase::LinkLost),
            "and the wait after it took the bar back"
        );
    }
}

/// The schedule ends, and says so once rather than once a frame. An
/// unbounded retry against a game the gateway has already finished would
/// spin until the player closed the window — and "that game is over"
/// arrives as a refusal string, not as something a client can match on.
#[test]
fn a_table_that_cannot_be_reached_stops_and_says_so() {
    let (mut app, _link, dials) = app_with(LinkState::Down, ORDINARY);
    for _ in 0..80 {
        advance(&mut app, 20.0);
    }
    let made = *dials.lock().unwrap();
    assert!(made >= Retry::GIVE_UP as usize, "{made} dials");
    for _ in 0..80 {
        advance(&mut app, 20.0);
    }
    assert_eq!(*dials.lock().unwrap(), made, "it stopped for good");
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkGaveUp)
    );

    // Counted as they were written rather than read off the buffer at the
    // end: `Messages` is double-buffered and drops what nobody read
    // within two frames, so a test that looked afterwards would find
    // nothing however many had been sent.
    assert_eq!(
        app.world().resource::<Unreachables>().0,
        1,
        "told once, not once a frame"
    );
}

/// A table that waits 180 s, the default since 10.10.2026, is dialled
/// until its window has passed, not for the two minutes twelve dials take
/// (owner, 22.10.2026: "the connection was lost and is not restored by
/// itself"). The old code gave up at 120.5 s. And since its server may have
/// restarted, for as long as that takes and its players then have.
#[test]
fn a_table_with_a_long_window_is_dialled_until_it_ends() {
    let (mut app, _link, dials) = app_with(LinkState::Down, Window::secs(180));
    for _ in 0..595 {
        advance(&mut app, 1.0);
        assert_ne!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(Phrase::LinkGaveUp),
            "given up inside the window"
        );
    }
    assert!(
        *dials.lock().unwrap() > Retry::GIVE_UP as usize,
        "still dialling at 595 s: {}",
        *dials.lock().unwrap()
    );
    assert_eq!(app.world().resource::<Unreachables>().0, 0);
    for _ in 0..300 {
        advance(&mut app, 1.0);
    }
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkGaveUp),
        "and past it, stopped and said so"
    );
    assert_eq!(app.world().resource::<Unreachables>().0, 1);
}

/// A host whose every dial the table refuses (`401` on the ticket), as a
/// seat whose Central sign-in ended is refused on every dial.
struct RefusedHost {
    dials: Arc<Mutex<u32>>,
}

impl DuelHost for RefusedHost {
    fn poll(&mut self) -> Vec<HostMessage> {
        Vec::new()
    }
    fn submit(&mut self, _: PlayerAction) {}
    fn ready(&mut self) {}
    fn seat(&self) -> PlayerId {
        PlayerId::new(0)
    }
    fn link(&self) -> LinkState {
        LinkState::Down
    }
    fn reconnect(&mut self) -> Result<(), String> {
        *self.dials.lock().unwrap() += 1;
        Ok(())
    }
    fn ticket_refusals(&self) -> u32 {
        *self.dials.lock().unwrap()
    }
}

/// Refused on every dial, the seat is told its sign-in ended and how to get
/// back, rather than that the table cannot be reached.
#[test]
fn a_seat_refused_on_every_dial_is_told_its_sign_in_ended() {
    let (mut app, _link, _dials) = app_with(LinkState::Down, ORDINARY);
    let dials = Arc::new(Mutex::new(0));
    app.insert_resource(InstalledHost(Box::new(RefusedHost {
        dials: Arc::clone(&dials),
    })));
    for _ in 0..80 {
        advance(&mut app, 20.0);
    }
    assert_eq!(*dials.lock().unwrap(), Retry::GIVE_UP);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkSignInEnded)
    );
    assert_eq!(
        app.world().resource::<Unreachables>().0,
        1,
        "given up, once"
    );
}

/// A table that refused this client's protocol is never dialled again
/// A seat the gateway closed for good stays closed: a ban and an ended session
/// answer every dial the same, so the bar says which it was, and not that the
/// connection is coming back.
#[test]
fn a_seat_the_gateway_closed_is_never_dialled_again() {
    for said in [Phrase::RefusalBanned, Phrase::RefusalSessionEnded] {
        let (mut app, _link, dials) = app_with(LinkState::Closed(said), ORDINARY);
        for _ in 0..80 {
            advance(&mut app, 20.0);
        }
        assert_eq!(*dials.lock().unwrap(), 0, "nothing a dial can change");
        assert_eq!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(said)
        );
        assert_eq!(
            app.world().resource::<Unreachables>().0,
            1,
            "given up, once"
        );
    }
}

/// (#271): only an update on one side changes its answer. The player is told
/// which side is behind, and the duel is given up once.
#[test]
fn a_table_that_refused_the_protocol_is_never_dialled_again() {
    let ours = baylee_protocol::PROTOCOL_VERSION;
    for (table, said) in [
        (ours + 1, Phrase::ClientOutdated),
        (ours - 1, Phrase::TableOlder),
    ] {
        let (mut app, _link, dials) = app_with(LinkState::Refused { table }, ORDINARY);
        for _ in 0..80 {
            advance(&mut app, 20.0);
        }
        assert_eq!(*dials.lock().unwrap(), 0, "a refusal is not an outage");
        assert_eq!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(said),
            "a table speaking {table}"
        );
        assert_eq!(
            app.world().resource::<Unreachables>().0,
            1,
            "given up, once"
        );
    }
}

/// A table too new for this client says how far the client's own update is,
/// and that the player has to fetch it only where that is so.
#[test]
fn a_table_that_is_too_new_says_how_far_this_clients_update_is() {
    use baylee_client_core::updating::Updating;
    let table = baylee_protocol::PROTOCOL_VERSION + 1;
    let (mut app, _link, _dials) = app_with(LinkState::Refused { table }, ORDINARY);
    for stands in [Updating::Awaited, Updating::Arriving, Updating::Ready] {
        app.insert_resource(OwnUpdate(stands));
        advance(&mut app, 1.0);
        let note = app.world().resource::<Duel>().link_note.unwrap();
        assert_eq!(note.phrase, stands.at_a_table());
        assert_ne!(note.phrase, Phrase::ClientOutdated);
    }
}

/// A table that comes back takes the notice off the bar and resets the
/// schedule, so the *next* drop is dialled promptly rather than at the
/// cap the last one ended on.
#[test]
fn a_table_that_comes_back_clears_the_notice_and_the_schedule() {
    let (mut app, link, dials) = app_with(LinkState::Down, ORDINARY);
    for _ in 0..4 {
        advance(&mut app, 20.0);
    }
    let during = *dials.lock().unwrap();
    assert!(during >= 4, "it was dialling: {during}");

    *link.lock().unwrap() = LinkState::Up;
    advance(&mut app, 0.1);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        None
    );
    assert_eq!(*dials.lock().unwrap(), during, "and stopped dialling");

    // The *next* drop is a hiccup again, not the outage this one became.
    // Eighty seconds ago the house was being announced; a player whose link
    // wobbles for a frame should not be told that a second time.
    *link.lock().unwrap() = LinkState::Down;
    advance(&mut app, 0.1);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "the new drop inherited the old one's outage"
    );

    // Down again: prompt, not at the cap the last outage ended on.
    advance(&mut app, 0.6);
    assert_eq!(
        *dials.lock().unwrap(),
        during + 1,
        "the next drop starts the schedule over"
    );
}

/// The counter-test #103 asks for, and the defect it names: at a table that
/// hands no chair over, the bar must never say the house will answer for the
/// seat.
///
/// `reconnect_secs: None` is what a zero `HouseRules::reconnect_window_secs`
/// looks like by the time it reaches a client, and zero there means *no
/// deadline at all* rather than *at once* — `EngineRunner::clock` returns
/// `None` and `a_table_that_never_gives_up_a_chair_never_takes_one` pins it.
/// The chair is held for as long as the player is away.
///
/// Against the old code this bar turned to `LinkStandIn` eight seconds in and
/// went on promising a handover for the rest of the outage, at a table where
/// there was never going to be one. The first sentence — the connection
/// dropped, it is being dialled — is true for the whole of it.
#[test]
fn a_table_that_holds_the_chair_forever_never_announces_the_house() {
    let (mut app, _link, _dials) = app_with(LinkState::Down, Window::Forever);
    for frame in 0..30 {
        advance(&mut app, 1.0);
        assert_eq!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(Phrase::LinkLost),
            "second {frame} of an outage at a table that waits forever"
        );
    }
}

/// A client that has not been told what table it is at promises nothing
/// either, for a different reason: there the handover is known not to be
/// coming, here it is unknown, and asserting it is a fabrication in both
/// cases.
///
/// Reachable rather than defensive — a dial that fails before `GameStatic`
/// lands leaves a duel that knows its seat and not its house rules.
#[test]
fn a_client_that_was_never_told_its_table_promises_nothing() {
    let (mut app, _link, _dials) = app_with(LinkState::Down, Window::Unknown);
    advance(&mut app, Retry::PATIENCE + 20.0);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost)
    );
}

/// Even a short configured window does not confirm what happened remotely.
#[test]
fn a_five_second_window_does_not_confirm_a_handover() {
    let (mut app, _link, _dials) = app_with(LinkState::Down, Window::secs(5));
    advance(&mut app, 4.0);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "four seconds is still inside a five-second window"
    );
    advance(&mut app, 2.0);
    assert_eq!(
        app.world().resource::<Duel>().link_note.map(|n| n.phrase),
        Some(Phrase::LinkLost),
        "the local timer cannot confirm the handover"
    );
}

/// A table whose link is up is not written by the system that watches it:
/// the duel stays unchanged from one frame to the next. Red while the
/// connection note was cleared by assignment on every frame.
#[test]
fn a_live_link_leaves_the_duel_unchanged() {
    let (mut app, _link, _dials) = app_with(LinkState::Up, Window::Unknown);
    app.update();
    let tick = app.world().read_change_tick();
    app.update();
    let duel = app.world().resource_ref::<Duel>();
    assert!(
        !duel
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick()),
        "a live link wrote the duel"
    );
}

/// Nobody waits for a spectator and the house plays no seat of theirs, whoever else
/// is at the table: all the bar can say is that the connection is lost. It said "the
/// game is paused until you are back" to someone the game had never waited for.
#[test]
fn a_spectator_is_told_only_that_the_connection_is_lost() {
    for alone_with_the_house in [false, true] {
        let (mut app, _link, _dials) = app_with(LinkState::Down, ORDINARY);
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.watching = true;
        if alone_with_the_house {
            duel.statics.as_mut().expect("told").seats[1] = opponent(true);
        }
        advance(&mut app, Retry::PATIENCE + 1.0);
        assert_eq!(
            app.world().resource::<Duel>().link_note.map(|n| n.phrase),
            Some(Phrase::LinkLost),
        );
    }
}

/// A duel asked "pay 2 life?" about the ability it just activated, whose two
/// symbols the player settled as mana and then life.
fn asked_about_two_symbols(duel: &mut Duel) {
    let me = PlayerId::new(0);
    duel.curtain_up = true;
    duel.life_answers = Some(phyrexian::LifeAnswers::of_an_ability(&[false, true]));
    duel.interaction = Some(Interaction::new(
        Pending::YesNo {
            player: me,
            prompt: baylee_engine::choice::YesNoPrompt::PayLife {
                amount: 2,
                permanent: None,
            },
            source: Some(baylee_core::ids::AbilityRef::new(
                baylee_core::ids::CardIndex::new(1),
                0,
            )),
        },
        me,
    ));
}

/// A ranked hold drops what was on its way out. The answer dropped with it is
/// still the one the standing question gets: before, the next symbol's went
/// out in its place and 2 life were paid for the wrong one.
#[test]
fn an_answer_about_life_lost_with_the_link_is_given_again() {
    let (mut app, link, _dials) = app_with(LinkState::Up, ORDINARY);
    app.add_message::<Sent>()
        .add_systems(PostUpdate, super::flush_outbox);
    let no = [PlayerAction::YesNo(false)];
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        asked_about_two_symbols(&mut duel);
        take_the_chosen_life(&mut duel);
        assert_eq!(duel.outbox, no);
    }
    *link.lock().unwrap() = LinkState::RankedHold(Phrase::RankedHostHold);
    app.update();
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        assert!(duel.outbox.is_empty() && duel.link_note.is_some());
        take_the_chosen_life(&mut duel);
        assert!(duel.outbox.is_empty(), "nothing leaves while it is held");
    }
    *link.lock().unwrap() = LinkState::Up;
    app.update();
    let mut duel = app.world_mut().resource_mut::<Duel>();
    take_the_chosen_life(&mut duel);
    assert_eq!(duel.outbox, no, "the first symbol's answer, again");
    // Sent this time, and the second symbol's question gets its own.
    duel.take_outbox();
    let asked = duel.interaction.take().expect("a question");
    duel.interaction = Some(Interaction::new(asked.pending().clone(), PlayerId::new(0)));
    take_the_chosen_life(&mut duel);
    assert_eq!(duel.outbox, [PlayerAction::YesNo(true)]);
}

/// An answer that had left when the hold came may have arrived or not. The
/// question standing after it is then the player's: the next symbol's answer
/// could be 2 life for the one before.
#[test]
fn an_answer_about_life_that_may_be_lost_leaves_the_rest_to_the_player() {
    let (mut app, link, _dials) = app_with(LinkState::Up, ORDINARY);
    app.add_message::<Sent>()
        .add_systems(PostUpdate, super::flush_outbox);
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        asked_about_two_symbols(&mut duel);
        take_the_chosen_life(&mut duel);
        assert_eq!(duel.take_outbox(), [PlayerAction::YesNo(false)]);
        // Something else waits to go when the hold comes.
        duel.outbox.push(PlayerAction::SetPriorityHold(
            baylee_engine::choice::PriorityHold::Always,
        ));
    }
    *link.lock().unwrap() = LinkState::RankedHold(Phrase::RankedHostHold);
    app.update();
    *link.lock().unwrap() = LinkState::Up;
    app.update();
    let mut duel = app.world_mut().resource_mut::<Duel>();
    assert!(duel.interaction.is_some());
    take_the_chosen_life(&mut duel);
    assert!(duel.outbox.is_empty() && duel.life_answers.is_none());
}

/// A lost connection puts the armed deed down, and the life chosen for it
/// with it.
#[test]
fn a_reconnect_forgets_the_life_that_was_chosen() {
    let (mut app, link, _dials) = app_with(LinkState::Up, ORDINARY);
    app.update();
    {
        let mut duel = app.world_mut().resource_mut::<Duel>();
        asked_about_two_symbols(&mut duel);
        duel.pay_staged.pay_by_life(0b1);
        duel.pay_for = Some(PayFor::Armed(ObjectId::new(7, 0), RunEnd::Cast));
    }
    *link.lock().unwrap() = LinkState::Down;
    app.update();
    let duel = app.world().resource::<Duel>();
    assert_eq!((duel.pay_staged.by_life(), duel.pay_for), (0, None));
    assert!(duel.life_answers.is_none() && duel.settled_deed.is_none());
}
