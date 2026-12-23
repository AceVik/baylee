//! Explicit opt-in. The test binary accepts one private key assignment on
//! standard input. No endpoint overrides, real accounts, logs or vault writes.
use super::{Adapter, ApiAgent, ApiStatus, Config, ask};
use baylee_client_mcp::seat::{Command, Edit, Table};
use baylee_core::{
    mcp::{Mode, Table as Rules},
    preset::{GamePreset, RoomSetup, TableFormat},
};
use baylee_local_link::external::{ExternalEvent, ExternalStatus};
use std::{
    io::Read,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

fn bounded_agent(calls: Arc<AtomicUsize>) -> ApiAgent {
    assert_eq!(
        std::env::var("BAYLEE_LIVE_API_TEST").as_deref(),
        Ok("deepseek")
    );
    let mut input = Zeroizing::new(String::new());
    std::io::stdin()
        .take(4097)
        .read_to_string(&mut input)
        .unwrap();
    assert!(input.len() <= 4096);
    let key = Zeroizing::new(
        input
            .lines()
            .find_map(|line| line.trim().strip_prefix("BAYLEE_ADVENTURE_DEEPSEEK_KEY="))
            .expect("missing test key")
            .trim()
            .to_owned(),
    );
    let config = Config {
        adapter: Adapter::OpenAi,
        base: "https://api.deepseek.com".into(),
        model: "deepseek-v4-pro".into(),
        effort: Some("none".into()),
    };
    ApiAgent::new(move |prompt| {
        let n = calls.fetch_add(1, Ordering::SeqCst);
        if n >= 5 {
            return Err(ApiStatus::Quota);
        }
        eprintln!("DeepSeek request {}", n + 1);
        ask(&config, &key, prompt)
    })
}

fn duel() -> GamePreset {
    use baylee_core::{ids::PrintRef, preset::*};
    let island = baylee_cards::by_oracle_id("b2c6aa39-2d2a-459c-a555-fb48ba993373")
        .unwrap()
        .index;
    let chair = SeatSpec {
        controller: SeatController::Open,
        capabilities: SeatCapabilities::default(),
        deck: vec![
            DeckEntry {
                card: island,
                print: PrintRef::new(0),
                rule_print: None,
                choices: baylee_core::card_metadata::DeckChoices::default()
            };
            60
        ],
        sideboard: vec![],
        commanders: vec![],
        starting_life: None,
        starting_hand: None,
        starting_battlefield: vec![],
        emblems: vec![],
        team: None,
    };
    let mut other = chair.clone();
    other.controller = SeatController::Ai(AIProfile::default());
    GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed: 11,
        house_rules: HouseRules::default(),
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: vec![chair, other],
    }
}

fn wait<T>(table: &Table, mut read: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        assert_eq!(table.pairing(0).unwrap().api, Some(ApiStatus::Active));
        if let Some(result) = read() {
            return result;
        }
        assert!(Instant::now() < end, "agent timeout");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "billable DeepSeek requests, explicit opt-in and key via stdin only"]
fn deepseek_plays_synthetic_duel() {
    play(true);
}

#[test]
#[ignore = "billable DeepSeek deck creation and game, requires opt-in and key via stdin"]
fn deepseek_creates_and_plays_own_deck() {
    play(false);
}

fn play(assigned: bool) {
    let calls = Arc::new(AtomicUsize::new(0));
    let table = Table::open(None).unwrap();
    table
        .pair_with_agent(0, false, Some(bounded_agent(calls.clone())))
        .unwrap();
    let rules = Rules {
        online: false,
        waiting: true,
        preset: RoomSetup {
            starting_life: 20,
            ..RoomSetup::default()
        },
        format_policy: TableFormat::Host,
        mode: Mode::Duel,
        deck_format: Some("freeform".into()),
        engine_format: None,
        decision_secs: None,
        reconnect_secs: None,
        ban_list: None,
        admitted_formats: Vec::new(),
        deck_rules_strict: false,
        seats: vec![],
    };
    table.publish_setup(0, rules, assigned.then(|| "Islands".into()), false);
    let edit = wait(&table, || table.take_setup(0));
    assert!(matches!(&edit.edit,Edit::Profile(p) if p.name.is_some() && p.valid()));
    table.finish_setup(edit, Ok(()));
    let mut preset = duel();
    if !assigned {
        let edit = wait(&table, || table.take_setup(0));
        let Edit::Deck(deck) = &edit.edit else {
            panic!("expected own deck")
        };
        assert!(!deck.name.is_empty() && deck.commanders.is_empty());
        let sample = preset.seats[0].deck[0];
        preset.seats[0].deck = deck
            .list
            .main
            .iter()
            .flat_map(|row| {
                std::iter::repeat_n(
                    baylee_core::preset::DeckEntry {
                        card: row.card,
                        ..sample
                    },
                    row.count as usize,
                )
            })
            .collect();
        let count = preset.seats[0].deck.len();
        assert!(count >= 60, "generated deck has only {count} cards");
        eprintln!("Named deck with {count} cards");
        table.finish_setup(edit, Ok(()));
    }
    wait(&table, || table.pairing(0).unwrap().ready.then_some(()));
    let binding = table.external()[0];
    let seat = binding.seat;
    let generation = binding.generation;
    table.configure_game(&preset);
    let mut game = baylee_gamehost::Session::new(&preset).unwrap();
    table.events([ExternalEvent::Static {
        seat,
        generation,
        statics: Box::new(game.game_static(seat)),
    }]);
    let decisions = if assigned { 4 } else { 3 };
    for number in 1..=decisions {
        let _ = game.pump();
        let (choice, view) = game.view_for(seat).expect("agent decision");
        table.events([ExternalEvent::State {
            seat,
            generation,
            view: Box::new(view),
            decision: Some((number, Box::new(choice))),
        }]);
        let Command::Submit {
            request,
            action,
            decision,
            ..
        } = wait(&table, || table.commands().into_iter().next())
        else {
            panic!("no submission")
        };
        assert_eq!(decision, number);
        game.act(seat, action).expect("engine accepts move");
        table.events([ExternalEvent::Receipt {
            seat,
            generation,
            request,
            status: ExternalStatus::Accepted,
        }]);
        eprintln!("Engine accepted decision {number}");
    }
    assert!(calls.load(Ordering::SeqCst) <= 5);
    table.close();
}
