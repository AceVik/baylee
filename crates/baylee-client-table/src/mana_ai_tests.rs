//! The Mana-AI on the click path (`mana_ai`, `MANA-CLIENT-TESTPLAN.md` G8,
//! G9, H4), on real tables: a `Session` at the seat's first main phase,
//! its view and its question in a `Duel`.
//!
//! The process has one engine (`mana_ai::with`); a test that asks it or
//! installs another holds [`ENGINE_SERIAL`] and puts the built-in engine
//! back when it is done.

use std::sync::{Mutex, MutexGuard};

use baylee_ai::mana::model::{LoadError, Model, contrary};
use baylee_ai::mana::{Engine, Outside, Payment};
use baylee_core::preset::{AIProfile, FormatId, SeatController};
use baylee_engine::choice::PlayerAction;

use super::*;

/// Held by every test of this crate that asks the process's engine.
pub(crate) static ENGINE_SERIAL: Mutex<()> = Mutex::new(());

/// [`ENGINE_SERIAL`], whatever a panicking holder left.
pub(crate) fn engine_serial() -> MutexGuard<'static, ()> {
    ENGINE_SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Puts the built-in engine back when dropped.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        mana_ai::install(Engine::embedded());
    }
}

const ME: PlayerId = PlayerId::new(0);

/// The house deck behind the hands.
const DECK: &str = include_str!("../../../data/decks/victory.txt");

/// A duel at `ME`'s first main phase holding `hand` with `board` in play,
/// and the hand card `spell`.
pub(crate) fn scene(hand: &[&str], board: &[&str], spell: &str) -> (Duel, ObjectId) {
    let deck = baylee_cards::decks::house_deck(DECK).expect("the victory deck");
    let mut preset = baylee_cards::decks::preset_for_all(915, &[&deck, &deck]);
    preset.format = FormatId::Freeform;
    preset.modifiers.clear();
    preset.house_rules.starting_player = Some(ME.get());
    let card = |name: &str| {
        let mut entry = preset.seats[0].deck[0];
        entry.card = baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("card {name}"));
        entry.rule_print = None;
        entry.choices = baylee_core::card_metadata::DeckChoices::default();
        entry
    };
    let hand: Vec<_> = hand.iter().map(|name| card(name)).collect();
    let board: Vec<_> = board.iter().map(|name| card(name)).collect();
    for (at, spec) in preset.seats.iter_mut().enumerate() {
        spec.controller = SeatController::Ai(AIProfile::STEADY);
        spec.commanders.clear();
        spec.starting_hand = Some(if at == 0 { hand.clone() } else { Vec::new() });
        spec.starting_battlefield = if at == 0 { board.clone() } else { Vec::new() };
    }
    let mut session = baylee_gamehost::Session::new(&preset).expect("a table");
    session.take_over(ME);
    session.take_over(PlayerId::new(1));
    for _ in 0..96 {
        let player = session.pending().asked().expect("someone is asked");
        if player == ME
            && matches!(session.pending(), Pending::Priority { .. })
            && let Some((pending, view)) = session.view_for_with_context(ME)
            && view.active == ME
            && matches!(view.phase, baylee_view::Phase::FirstMain)
            && view.stack.is_empty()
        {
            let card = view
                .hand
                .iter()
                .find(|hand| hand.name == spell)
                .unwrap_or_else(|| panic!("no {spell} in hand"))
                .id;
            let duel = Duel {
                view: Some(view),
                interaction: Some(Interaction::new(pending, ME)),
                mana_format: Some(FormatId::Commander as u8),
                ..Duel::default()
            };
            return (duel, card);
        }
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            _ => PlayerAction::PassPriority,
        };
        session.act(player, action).expect("a setup answer");
    }
    panic!("the main phase was not reached");
}

#[test]
fn preview_and_click_agree_and_hover_never_records_a_payment() {
    let mut engine = Engine::embedded();
    for (name, mut duel, card) in scenes() {
        for mode in [Payment::Net, Payment::Heuristic] {
            duel.mana_payment = mode;
            let before = *engine.ledger().counts();
            let preview = mana_ai::plan_for(&mut engine, &duel, card, false);
            assert_eq!(before, *engine.ledger().counts());
            assert!(preview.is_some(), "{name}");
            assert_eq!(preview, mana_ai::to_play_with(&mut engine, &duel, card));
        }
    }
}

#[test]
fn hover_lights_sources_but_never_arms_a_card_or_outlives_the_hover() {
    let _guard = engine_serial();
    let (mut duel, card) = scene(
        &["Wild Nacatl"],
        &["Forest", "Snow-Covered Forest"],
        "Wild Nacatl",
    );
    duel.hovered = Some(card);
    duel.reachable.insert(card);
    let mut app = App::new();
    app.insert_resource(duel)
        .add_systems(Update, mana_ai::refresh);
    app.update();
    let duel = app.world().resource::<Duel>();
    assert!(matches!(duel.proposing(), Proposing::Nothing));
    assert!(matches!(duel.lighting(), Proposing::Paying { .. }));
    assert_eq!(duel.mana_preview.as_ref().unwrap().free, 1);
    app.world_mut().resource_mut::<Duel>().hovered = None;
    app.update();
    let duel = app.world().resource::<Duel>();
    assert!(duel.mana_preview.is_none());
    assert!(matches!(duel.lighting(), Proposing::Nothing));
}

/// S0–S3 of the test plan, each with the spell it asks about.
fn scenes() -> Vec<(&'static str, Duel, ObjectId)> {
    let s0 = scene(
        &["Wild Nacatl"],
        &["Forest", "Snow-Covered Forest"],
        "Wild Nacatl",
    );
    let s1 = scene(
        &["Elvish Visionary", "Thassa's Oracle"],
        &["Forest", "Forest", "Forest", "Island", "Island"],
        "Elvish Visionary",
    );
    let s2 = scene(
        &["Wild Nacatl", "Opt"],
        &["Forest", "Island", "Yavimaya Coast"],
        "Wild Nacatl",
    );
    let s3 = scene(
        &["Cultivate", "Eternal Witness"],
        &["Forest", "Forest", "Arcane Signet", "Llanowar Elves"],
        "Eternal Witness",
    );
    vec![
        ("S0", s0.0, s0.1),
        ("S1", s1.0, s1.1),
        ("S2", s2.0, s2.1),
        ("S3", s3.0, s3.1),
    ]
}

/// G8: with the switch on "Heuristik" a click arms the client's own plan,
/// on the built-in model and on the contrary one.
#[test]
fn heuristic_mode_arms_the_clients_plan() {
    for (name, mut duel, card) in scenes() {
        duel.mana_payment = Payment::Heuristic;
        let planned = mana_for(&duel, card);
        assert!(planned.is_some(), "{name}: the client plans a payment");
        let mut contrary = Engine::with(Model::unverified(&contrary(16)));
        for (model, engine) in [
            ("built-in", &mut Engine::embedded()),
            ("contrary", &mut contrary),
        ] {
            assert_eq!(
                mana_ai::to_play_with(engine, &duel, card),
                planned,
                "{name}, {model} model"
            );
            assert_eq!(
                engine.ledger().counts().decisions,
                1,
                "{name}, {model} model"
            );
        }
    }
}

/// G9: lighting the cards a click could cast asks the Mana-AI nothing.
#[test]
fn reach_does_not_ask_the_net() {
    let _serial = engine_serial();
    let _restore = Restore;
    mana_ai::install(Engine::embedded());
    // A test of this crate that clicks without [`ENGINE_SERIAL`] may count a
    // decision in the same moment: a lighting that asked the net would count
    // one every time, so one quiet try in five is the answer.
    for (name, duel, card) in scenes() {
        let quiet = (0..5).any(|_| {
            let before = mana_ai::with(|engine| engine.ledger().counts().decisions);
            let lit = crate::reach::reachable(&duel);
            assert!(lit.contains(&card), "{name}: the spell is lit");
            let after = mana_ai::with(|engine| engine.ledger().counts().decisions);
            after == before
        });
        assert!(quiet, "{name}: lighting asked the net");
    }
}

/// H4: without a model every click pays the client's plan, each counted as
/// a fallback for want of a model, and the setting stays "Mana-AI".
#[test]
fn without_a_model_a_click_pays_the_clients_plan() {
    let _serial = engine_serial();
    let _restore = Restore;
    mana_ai::install(Engine::with(Err(LoadError::NoneEmbedded)));
    let mut local = Engine::with(Err(LoadError::NoneEmbedded));
    let mut clicks = 0;
    for (name, duel, card) in scenes().into_iter().skip(1) {
        assert_eq!(duel.mana_payment, Payment::Net);
        let planned = mana_for(&duel, card);
        assert!(planned.is_some(), "{name}: the client plans a payment");
        assert_eq!(mana_ai::to_play(&duel, card), planned, "{name}");
        assert_eq!(
            mana_ai::to_play_with(&mut local, &duel, card),
            planned,
            "{name}"
        );
        assert_eq!(duel.mana_payment, Payment::Net, "{name}: the setting stays");
        clicks += 1;
    }
    // Exact on an engine of the test's own; at least as many on the
    // process's, which a test that clicks without the lock may add to.
    let counts = *local.ledger().counts();
    assert_eq!(counts.decisions, clicks, "{counts:?}");
    assert_eq!(counts.fallbacks, clicks, "{counts:?}");
    assert_eq!(counts.outside_of(Outside::NoModel), clicks, "{counts:?}");
    let global = mana_ai::with(|engine| *engine.ledger().counts());
    assert!(global.outside_of(Outside::NoModel) >= clicks, "{global:?}");
    assert!(global.fallbacks >= clicks, "{global:?}");
    assert!(mana_ai::with(|engine| engine.model().is_err()));
}

/// An app running only the arrangement's chooser, which mirrors the
/// device's setting into the duel.
fn chooser(duel: Duel, settings: Option<crate::settings::ClientSettings>) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<crate::arrangement::ArrangementFrame>()
        .insert_resource(duel)
        .add_systems(Update, crate::arrangement::choose);
    if let Some(settings) = settings {
        app.insert_resource(settings);
    }
    app
}

/// I6: after a frame the duel's switch is the device's setting, both ways;
/// without settings it stays the net; a change in the middle of a game
/// holds from the next payment.
#[test]
fn the_duel_mirrors_the_setting() {
    use baylee_client_core::tableview::ManaPayment;
    let mut bare = chooser(Duel::default(), None);
    bare.update();
    assert_eq!(bare.world().resource::<Duel>().mana_payment, Payment::Net);

    let (_, s0, card) = scenes().into_iter().next().expect("S0");
    let settings = crate::settings::ClientSettings {
        mana_payment: ManaPayment::Heuristic,
        ..crate::settings::ClientSettings::default()
    };
    let mut app = chooser(s0, Some(settings));
    app.update();
    assert_eq!(
        app.world().resource::<Duel>().mana_payment,
        Payment::Heuristic
    );
    let mut engine = Engine::with(Model::unverified(&contrary(16)));
    let planned = mana_for(app.world().resource::<Duel>(), card);
    let heuristic = mana_ai::to_play_with(&mut engine, app.world().resource::<Duel>(), card);
    assert_eq!(heuristic, planned, "Heuristik plays the client's plan");

    app.world_mut()
        .resource_mut::<crate::settings::ClientSettings>()
        .mana_payment = ManaPayment::Net;
    app.update();
    assert_eq!(app.world().resource::<Duel>().mana_payment, Payment::Net);
    let net = mana_ai::to_play_with(&mut engine, app.world().resource::<Duel>(), card);
    assert!(
        engine.assessment().disagrees(),
        "S0: the contrary model must disagree with the planner"
    );
    assert_ne!(net, planned, "the next payment is the net's");
}

/// An app running only the duel's command handler.
fn opener() -> App {
    let mut app = App::new();
    app.add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<DuelPhase>()
        .init_resource::<Duel>()
        .add_message::<DuelCommand>()
        .add_message::<OpeningFormat>()
        .add_systems(Update, handle_commands);
    app
}

/// I7: the format a table's rules name by key; the format told in the
/// frame a duel opens is the duel's, and the next duel opened without one
/// has none; without a format every payment is left to the heuristic and
/// counted so.
#[test]
fn the_opening_format_is_the_duels_and_does_not_leak() {
    assert_eq!(
        OpeningFormat::of_key(Some("commander")),
        OpeningFormat(Some(0))
    );
    assert_eq!(
        OpeningFormat::of_key(Some("Highlander")),
        OpeningFormat(Some(1))
    );
    assert_eq!(
        OpeningFormat::of_key(Some("freeform")),
        OpeningFormat(Some(2))
    );
    assert_eq!(
        OpeningFormat::of_key(Some("Standard")),
        OpeningFormat(Some(2))
    );
    assert_eq!(OpeningFormat::of_key(Some("modern")), OpeningFormat(None));
    assert_eq!(OpeningFormat::of_key(None), OpeningFormat(None));

    let mut app = opener();
    app.update();
    app.world_mut().write_message(OpeningFormat(Some(1)));
    app.world_mut().write_message(DuelCommand::Open);
    app.update();
    assert_eq!(app.world().resource::<Duel>().mana_format, Some(1));
    app.world_mut().write_message(DuelCommand::Close);
    app.update();
    app.update();
    app.world_mut().write_message(DuelCommand::Open);
    app.update();
    assert_eq!(
        app.world().resource::<Duel>().mana_format,
        None,
        "the last game's format leaked into this one"
    );

    for (name, mut duel, card) in scenes() {
        duel.mana_format = None;
        let planned = mana_for(&duel, card);
        let mut engine = Engine::with(Model::unverified(&contrary(16)));
        assert_eq!(
            mana_ai::to_play_with(&mut engine, &duel, card),
            planned,
            "{name}"
        );
        let counts = *engine.ledger().counts();
        assert_eq!(
            counts.outside_of(Outside::FormatUnknown),
            1,
            "{name}: {counts:?}"
        );
        assert_eq!(counts.fallbacks, 1, "{name}: {counts:?}");
    }
}

/// I8: the planner a stream names is the switch's, and a gateway takes a
/// batch with either.
#[test]
fn the_planner_named_is_the_switchs() {
    use baylee_protocol::mana::{Batch, CONTRACT, Line, Step, Stray, TapWay};
    for (payment, planner) in [(Payment::Net, "mana-net"), (Payment::Heuristic, "manaplan")] {
        let duel = Duel {
            mana_payment: payment,
            ..Duel::default()
        };
        let client = duel.mana_client();
        assert_eq!(client.planner, planner);
        let batch = Batch {
            contract: CONTRACT.to_owned(),
            seat: 0,
            from: 0,
            client,
            lines: vec![Line::Stray(Stray {
                t: 0,
                step: Step {
                    source: 1,
                    tap: TapWay::Intrinsic,
                    color: None,
                    second: None,
                },
                n: None,
            })],
        };
        assert_eq!(batch.check(), Ok(()), "{planner}");
    }
}
