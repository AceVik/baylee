//! The comparison sender's limits (`MANA-CLIENT-TESTPLAN.md` J7), with the
//! transport replaced by a recorder (`fetch` below) and the clock rewound in
//! the sender's own state: nothing leaves the process.
//!
//! The client's Mana-AI engine is process-global (`mana_ai`); every test
//! here holds [`SERIAL`] while it fills that engine's ledger and puts the
//! built-in engine back when it is done.

use std::sync::MutexGuard;

use baylee_ai::mana::{Engine, Ledger, Payment, model};
use baylee_client_table::{Duel, mana_ai};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{CastModeKind, Pending, PlayerAction};
use baylee_view::{GameStatic, SeatIdentity};

use super::*;

/// One request the sender made, and the callback that answers it.
struct Sent {
    url: String,
    body: Vec<u8>,
    authorization: Option<String>,
    answer: Box<dyn FnOnce(ehttp::Result<ehttp::Response>) + Send>,
}

/// What the sender sent and nobody has answered yet, oldest first.
static SENT: Mutex<Vec<Sent>> = Mutex::new(Vec::new());

/// One test at a time touches the global engine and [`SENT`].
static SERIAL: Mutex<()> = Mutex::new(());

/// The transport in tests: records the request; the test answers it.
pub(super) fn fetch(
    request: ehttp::Request,
    on_done: impl 'static + Send + FnOnce(ehttp::Result<ehttp::Response>),
) {
    let authorization = request.headers.get("Authorization").map(str::to_owned);
    sent().push(Sent {
        url: request.url,
        body: request.body,
        authorization,
        answer: Box::new(on_done),
    });
}

fn sent() -> MutexGuard<'static, Vec<Sent>> {
    SENT.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// How many requests wait for an answer.
fn waiting() -> usize {
    sent().len()
}

/// The oldest request's batch, still unanswered.
fn batch() -> wire::Batch {
    let sent = sent();
    let first = sent.first().expect("a batch was sent");
    serde_json::from_slice(&first.body).expect("the body is a batch")
}

/// Answers the oldest request: `Some(status)`, or no answer at all.
fn reply(status: Option<u16>) -> wire::Batch {
    let first = sent().remove(0);
    let batch = serde_json::from_slice(&first.body).expect("the body is a batch");
    let result = status
        .map(|status| ehttp::Response {
            url: first.url.clone(),
            ok: (200..300).contains(&status),
            status,
            status_text: String::new(),
            headers: ehttp::Headers::default(),
            bytes: Vec::new(),
        })
        .ok_or_else(|| "no answer".to_owned());
    (first.answer)(result);
    batch
}

/// A table at gateway game `game` (empty for a local or Tower table), the
/// lobby signed in at a gateway, the built-in engine with an empty ledger.
struct Harness {
    app: App,
    _serial: MutexGuard<'static, ()>,
}

impl Drop for Harness {
    fn drop(&mut self) {
        mana_ai::install(Engine::embedded());
        sent().clear();
    }
}

const GATEWAY: &str = "http://gateway.test";

fn statics(game: &str) -> GameStatic {
    GameStatic {
        view_version: 0,
        game_id: game.to_owned(),
        your_seat: PlayerId::new(1),
        seats: (0..4)
            .map(|seat| SeatIdentity {
                player: PlayerId::new(seat),
                display_name: format!("seat {seat}"),
                is_ai: seat != 1,
                away: false,
                team: None,
                guest: false,
            })
            .collect(),
        prints: Vec::new(),
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
    }
}

fn signed_in() -> LobbyState {
    let mut lobby = LobbyState::new();
    lobby
        .lobby
        .apply(baylee_client_core::lobby::LobbyEvent::LoggedIn {
            token: "tok".to_owned(),
            username: None,
        });
    lobby.gateway = GATEWAY.to_owned();
    lobby
}

fn harness(game: &str) -> Harness {
    let serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    sent().clear();
    mana_ai::install(Engine::embedded());
    let mut app = App::new();
    app.init_resource::<Sender>().add_systems(Update, send);
    let duel = Duel {
        statics: Some(statics(game)),
        mana_format: Some(0),
        ..Duel::default()
    };
    app.insert_resource(duel).insert_resource(signed_in());
    Harness {
        app,
        _serial: serial,
    }
}

impl Harness {
    fn frame(&mut self) {
        self.app.update();
    }

    fn sender(&mut self) -> Mut<'_, Sender> {
        self.app.world_mut().resource_mut::<Sender>()
    }

    /// Moves the sender's clock `by` into the past: the last batch (or the
    /// game's first sight) and any wait.
    fn rewind(&mut self, by: Duration) {
        let mut sender = self.sender();
        let back = |at: Instant| at.checked_sub(by).expect("an uptime past the rewind");
        sender.last = sender.last.map(back);
        sender.wait_until = sender.wait_until.map(back);
    }

    /// The game is seen and its first-sight gap has passed.
    fn seen(&mut self) {
        self.frame();
        self.rewind(GAP);
    }
}

/// `n` payments the net was not asked about, in the global ledger.
fn skipped(n: u32) {
    mana_ai::with(|engine| {
        for _ in 0..n {
            engine.skip(Payment::Net, Outside::FormatUnknown);
        }
    });
}

/// What the global ledger holds: (decisions, samples waiting).
fn held() -> (u32, usize) {
    mana_ai::with(|engine| {
        let ledger = engine.ledger();
        (ledger.counts().decisions, ledger.waiting())
    })
}

/// A ledger holding `n` samples (and `n` decisions): the contrary model on
/// S0 (`MANA-CLIENT-TESTPLAN.md` §G), where two Forests tie at the top of M
/// and the planner's is not the net's.
fn with_samples(n: usize) -> Ledger {
    use baylee_core::preset::{AIProfile, FormatId, SeatController};
    let deck = baylee_cards::decks::house_deck(include_str!("../../../../data/decks/victory.txt"))
        .expect("the victory deck");
    let mut preset = baylee_cards::decks::preset_for_all(915, &[&deck, &deck]);
    preset.format = FormatId::Freeform;
    preset.modifiers.clear();
    preset.house_rules.starting_player = Some(0);
    let card = |name: &str| {
        let mut entry = preset.seats[0].deck[0];
        entry.card = baylee_cards::decks::by_name(name).expect("a card of the pool");
        entry.rule_print = None;
        entry.choices = baylee_core::card_metadata::DeckChoices::default();
        entry
    };
    let hand = vec![card("Wild Nacatl")];
    let board = vec![card("Forest"), card("Snow-Covered Forest")];
    for (at, spec) in preset.seats.iter_mut().enumerate() {
        spec.controller = SeatController::Ai(AIProfile::STEADY);
        spec.commanders.clear();
        spec.starting_hand = Some(if at == 0 { hand.clone() } else { Vec::new() });
        spec.starting_battlefield = if at == 0 { board.clone() } else { Vec::new() };
    }
    let me = PlayerId::new(0);
    let mut session = baylee_gamehost::Session::new(&preset).expect("a table");
    session.take_over(me);
    session.take_over(PlayerId::new(1));
    let (legal, view) = loop {
        let player = session.pending().asked().expect("someone is asked");
        if let Pending::Priority { .. } = session.pending()
            && player == me
            && let Some((Pending::Priority { legal, .. }, view)) = session.view_for_with_context(me)
            && view.active == me
            && matches!(view.phase, baylee_view::Phase::FirstMain)
        {
            break (*legal, view);
        }
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            _ => PlayerAction::PassPriority,
        };
        session.act(player, action).expect("a setup answer");
    };
    let nacatl = view
        .hand
        .iter()
        .find(|hand| hand.name == "Wild Nacatl")
        .expect("Wild Nacatl in hand");
    let (cost, _) = baylee_ai::mana::price_of(&view, &legal, nacatl).expect("a price");
    let pool = view.seat(me).expect("the seat").mana_pool;
    let plan =
        baylee_ai::plan_for_spell(&cost, &pool, &view, &legal, nacatl.id, CastModeKind::Normal)
            .expect("a plan");
    let question = baylee_ai::mana::Question {
        view: &view,
        legal: &legal,
        spell: nacatl.id,
        way: CastModeKind::Normal,
        cost: &cost,
        format: Some(0),
    };
    let mut engine = Engine::with(model::Model::unverified(&model::contrary(16)));
    for _ in 0..n {
        let _ = engine.decide(
            Payment::Heuristic,
            &question,
            Some(plan.clone()),
            &mut |_| None,
        );
    }
    assert_eq!(
        engine.ledger().waiting(),
        n.min(baylee_ai::mana::SAMPLES_KEPT)
    );
    std::mem::take(engine.ledger())
}

/// Puts `ledger` in the global engine.
fn install_ledger(mut ledger: Ledger) {
    mana_ai::with(|engine| std::mem::swap(engine.ledger(), &mut ledger));
}

/// J7 (a): signed out, offline, at a local or Tower table (no gateway
/// game), without a lobby or a table: nothing is sent and the ledger is
/// left as it is.
#[test]
fn nothing_leaves_without_a_gateway_game() {
    type Case = (&'static str, fn(&mut App));
    let cases: [Case; 6] = [
        ("signed out", |app| {
            app.insert_resource(LobbyState::new());
        }),
        ("offline", |app| {
            app.world_mut().resource_mut::<LobbyState>().offline =
                Some(crate::lobby::offline::Offline::without_a_file());
        }),
        ("a local or Tower table", |app| {
            app.world_mut().resource_mut::<Duel>().statics = Some(statics(""));
        }),
        ("a table without statics", |app| {
            app.world_mut().resource_mut::<Duel>().statics = None;
        }),
        ("no lobby", |app| {
            app.world_mut().remove_resource::<LobbyState>();
        }),
        ("no table", |app| {
            app.world_mut().remove_resource::<Duel>();
        }),
    ];
    for (case, make) in cases {
        let mut harness = harness("g1");
        make(&mut harness.app);
        install_ledger(with_samples(3));
        skipped(2);
        for _ in 0..3 {
            harness.frame();
            harness.rewind(IDLE);
        }
        assert_eq!(waiting(), 0, "{case}: a batch was sent");
        assert_eq!(held(), (5, 3), "{case}: the ledger was touched");
    }
}

/// J7 (b): no batch while nothing was decided, even with a sample waiting,
/// idle, or over.
#[test]
fn no_batch_without_a_decision() {
    let mut harness = harness("g1");
    harness.seen();
    let mut ledger = with_samples(2);
    let _ = ledger.take_counts();
    install_ledger(ledger);
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(waiting(), 0);
    assert_eq!(held(), (0, 2));
}

/// J7 (c), (d): one batch in flight; the next not before 60 s after it.
#[test]
fn one_batch_in_flight_and_sixty_seconds_between() {
    let mut harness = harness("g1");
    harness.seen();
    install_ledger(with_samples(1));
    harness.frame();
    assert_eq!(waiting(), 1, "the first batch");
    let first = batch();
    assert_eq!(first.counts.decisions, 1);
    assert_eq!(first.samples.len(), 1);
    // In flight: nothing more, however long it takes.
    install_ledger(with_samples(1));
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(waiting(), 1, "a second batch while one is in flight");
    let _ = reply(Some(200));
    // Answered: 59 s after the last batch is still too early.
    let gap_less = GAP.checked_sub(Duration::from_secs(1)).expect("a gap");
    {
        let mut sender = harness.sender();
        sender.last = Some(Instant::now().checked_sub(gap_less).expect("uptime"));
    }
    harness.frame();
    assert!(!harness.sender().in_flight, "the answer was heard");
    assert_eq!(waiting(), 0, "a batch within 60 s of the last");
    harness.rewind(Duration::from_secs(1));
    harness.frame();
    assert_eq!(waiting(), 1, "a batch 60 s after the last");
}

/// J7 (e): at most 20 batches a game.
#[test]
fn at_most_twenty_batches_a_game() {
    let mut harness = harness("g1");
    harness.seen();
    let mut batches = 0;
    for _ in 0..25 {
        skipped(1);
        harness.rewind(IDLE);
        harness.frame();
        if waiting() == 1 {
            batches += 1;
            let _ = reply(Some(200));
            harness.frame();
        }
    }
    assert_eq!(batches, MOST_BATCHES);
    assert_eq!(MOST_BATCHES, 20);
}

/// J7 (f): at most 8 samples and 24 KiB of them a batch; the rest waits.
#[test]
fn a_batch_carries_eight_samples_at_most() {
    let mut harness = harness("g1");
    harness.seen();
    install_ledger(with_samples(32));
    harness.frame();
    let sent = batch();
    assert_eq!(sent.samples.len(), wire::MAX_SAMPLES);
    let bytes: usize = sent
        .samples
        .iter()
        .map(|sample| {
            sample.len() / 4 * 3 - sample.bytes().rev().take_while(|&b| b == b'=').count()
        })
        .sum();
    assert!(bytes <= wire::MAX_SAMPLES_BYTES, "{bytes} bytes of samples");
    assert_eq!(held(), (0, 32 - wire::MAX_SAMPLES));
}

/// J7 (g): a batch that fails (5xx, 429, no answer) hands its counts to the
/// next one; its samples are dropped; every decision is in a batch taken.
#[test]
fn a_failed_batch_hands_its_counts_on() {
    let mut harness = harness("g1");
    harness.seen();
    let mut decided = 0;
    let mut taken = 0;
    for (round, status) in [Some(503), Some(429), None, Some(500), Some(200)]
        .into_iter()
        .enumerate()
    {
        let round = u32::try_from(round).expect("a few rounds") + 1;
        install_ledger({
            let mut ledger = with_samples(1);
            let counts = mana_ai::with(|engine| engine.ledger().take_counts());
            ledger.put_back(&counts);
            ledger
        });
        skipped(round);
        decided += round + 1;
        harness.rewind(IDLE);
        harness.frame();
        assert_eq!(waiting(), 1, "round {round}");
        let sent = reply(status);
        assert_eq!(sent.samples.len(), 1, "round {round}: this round's sample");
        harness.frame();
        if status == Some(200) {
            taken += sent.counts.decisions;
        } else {
            assert_eq!(
                held().1,
                0,
                "round {round}: the failed batch's sample is gone"
            );
            assert!(
                harness.sender().wait_until.is_some(),
                "round {round}: a wait"
            );
        }
    }
    assert_eq!(taken, decided, "every decision rides in a batch taken");
    assert_eq!(held(), (0, 0));
}

/// J7 (h): 400, 401, 403 and 409 end the game's batches, 404 the session's;
/// after either the ledger is not taken from.
#[test]
fn a_refusal_stops_the_sender() {
    for status in [400, 401, 403, 409, 404] {
        let mut harness = harness("g1");
        harness.seen();
        skipped(1);
        harness.rewind(IDLE);
        harness.frame();
        let _ = reply(Some(status));
        harness.frame();
        install_ledger(with_samples(2));
        for _ in 0..3 {
            harness.rewind(IDLE);
            harness.frame();
        }
        assert_eq!(waiting(), 0, "{status}: a batch after the refusal");
        assert_eq!(held(), (2, 2), "{status}: the ledger was taken from");
        // A new game: another try after a refusal of the game, none after
        // one of the session.
        harness.app.world_mut().resource_mut::<Duel>().statics = Some(statics("g2"));
        harness.frame();
        skipped(1);
        harness.rewind(IDLE);
        harness.frame();
        assert_eq!(
            waiting(),
            usize::from(status != 404),
            "{status}: the next game"
        );
    }
}

/// J7 (i), this sender's half only: eight refusals here stop this sender
/// for the game and never for the session. The payment stream's sender
/// (`mana_sender`) has no transport seam and is not exercised: that it
/// keeps sending rests on its state being a resource of its own.
#[test]
fn refusals_here_stop_only_this_sender() {
    let mut harness = harness("g1");
    harness.app.init_resource::<crate::mana_sender::Sender>();
    harness.seen();
    for _ in 0..8 {
        skipped(1);
        harness.sender().stopped = false;
        harness.rewind(IDLE);
        harness.frame();
        let _ = reply(Some(400));
        harness.frame();
        assert!(harness.sender().stopped);
    }
    assert!(!harness.sender().session_stopped);
    assert!(
        harness
            .app
            .world()
            .contains_resource::<crate::mana_sender::Sender>()
    );
}

/// J7 (j): the model's name and the mode the batch carries.
#[test]
fn the_batch_names_its_model_and_mode() {
    let mut harness = harness("g1");
    harness.seen();
    skipped(1);
    harness.rewind(IDLE);
    harness.frame();
    let sent = reply(Some(200));
    assert!(sent.model.starts_with("bmn3-w64r2-"), "{}", sent.model);
    assert!(sent.model.len() <= wire::MAX_MODEL);
    assert_eq!(sent.mode, "net");
    assert_eq!((sent.seat, sent.seats, sent.format), (1, 4, Some(0)));
    assert_eq!(sent.check(), Ok(()));

    harness.app.world_mut().resource_mut::<Duel>().mana_payment = Payment::Heuristic;
    mana_ai::install(Engine::with(Err(model::LoadError::NoneEmbedded)));
    harness.frame();
    skipped(1);
    harness.rewind(IDLE);
    harness.frame();
    let sent = reply(Some(200));
    assert!(sent.model.starts_with("none: "), "{}", sent.model);
    assert!(sent.model.len() <= wire::MAX_MODEL);
    assert_eq!(sent.mode, "heuristic");
    assert_eq!(sent.check(), Ok(()));

    let long = model_name(Err("ü".repeat(200)));
    assert!(
        long.starts_with("none: ") && long.len() <= wire::MAX_MODEL,
        "{long}"
    );
    assert!(long.bytes().all(|b| (32..=126).contains(&b)));
}

/// What the oldest waiting request carried as its authorization.
fn sent_authorization() -> Option<String> {
    sent().first().and_then(|sent| sent.authorization.clone())
}

/// J7: a batch goes to the game's route at the lobby's gateway, with the
/// session's token.
#[test]
fn a_batch_goes_to_the_games_route() {
    let mut harness = harness("g1");
    harness.seen();
    skipped(1);
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(sent_authorization().as_deref(), Some("Bearer tok"));
    assert_eq!(sent()[0].url, format!("{GATEWAY}{}", wire::path("g1")));
}

/// J7 (k): the first frame of a new gateway game empties the ledger: what a
/// local game counted is in no batch.
#[test]
fn a_new_game_starts_an_empty_ledger() {
    let mut harness = harness("");
    install_ledger(with_samples(3));
    skipped(4);
    harness.frame();
    assert_eq!(held(), (7, 3), "a local table leaves the ledger alone");
    harness.app.world_mut().resource_mut::<Duel>().statics = Some(statics("g1"));
    harness.frame();
    assert_eq!(held(), (0, 0), "the new game's first frame empties it");
    assert_eq!(waiting(), 0);
    skipped(1);
    harness.rewind(IDLE);
    harness.frame();
    let sent = reply(Some(200));
    assert_eq!(sent.counts.decisions, 1);
    assert!(sent.samples.is_empty());
}

#[test]
fn a_late_failure_cannot_add_another_games_counts_or_delay_a_batch() {
    let mut harness = harness("g1");
    harness.seen();
    skipped(3);
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(waiting(), 1);
    harness.app.world_mut().resource_mut::<Duel>().statics = Some(statics("g2"));
    harness.frame();
    skipped(1);
    assert_eq!(reply(Some(503)).counts.decisions, 3);
    harness.frame();
    assert_eq!(held(), (1, 0));
    assert!(harness.sender().wait_until.is_none());
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(reply(Some(200)).counts.decisions, 1);
}

#[test]
fn a_late_refusal_from_another_gateway_cannot_stop_the_new_session() {
    let mut harness = harness("g1");
    harness.seen();
    skipped(3);
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(waiting(), 1);
    let mut lobby = signed_in();
    lobby.gateway = "https://other.test".to_owned();
    harness.app.insert_resource(lobby);
    harness.app.world_mut().resource_mut::<Duel>().statics = Some(statics("g2"));
    harness.seen();
    skipped(1);
    let _ = reply(Some(404));
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(waiting(), 1);
    assert_eq!(reply(Some(200)).counts.decisions, 1);
}

#[test]
fn a_new_gateway_session_rechecks_whether_comparisons_are_enabled() {
    let mut harness = harness("g1");
    harness.seen();
    skipped(1);
    harness.rewind(IDLE);
    harness.frame();
    let _ = reply(Some(404));
    harness.frame();
    assert!(harness.sender().session_stopped);
    harness.app.insert_resource(LobbyState::new());
    harness.frame();
    harness.app.insert_resource(signed_in());
    harness.app.world_mut().resource_mut::<Duel>().statics = Some(statics("g2"));
    harness.seen();
    skipped(1);
    harness.rewind(IDLE);
    harness.frame();
    assert_eq!(waiting(), 1);
}

/// J7 (l): the game's end sends a batch with no sample waiting, before the
/// five idle minutes.
#[test]
fn the_end_of_the_game_sends_a_batch() {
    let mut harness = harness("g1");
    harness.seen();
    skipped(2);
    harness.frame();
    assert_eq!(
        waiting(),
        0,
        "counts alone wait for a sample or five minutes"
    );
    harness.app.world_mut().resource_mut::<Duel>().interaction =
        Some(baylee_client_core::interaction::Interaction::new(
            Pending::GameOver(baylee_engine::win::GameResult {
                winner: Some(baylee_engine::win::Victor::Player(PlayerId::new(0))),
                reason: baylee_engine::win::EndReason::LastPlayerStanding,
            }),
            PlayerId::new(1),
        ));
    harness.frame();
    assert_eq!(waiting(), 1, "the end sends");
    assert_eq!(reply(Some(200)).counts.decisions, 2);
}
