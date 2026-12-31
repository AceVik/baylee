//! A kept game's row: its shape, what is kept, and that reading it back
//! gives the same game.

use super::restore::header_of;
use super::row::{Row, VERSION, keepable};
use crate::lobby::{Delegate, Kept, LobbyGame, LobbySeat, LobbyState, SeatKind};
use baylee_core::card_metadata::RulesMetadata;
use baylee_core::preset::{AIProfile, FormatId, GamePreset, HouseRules};
use baylee_protocol::execution::{Identity, Variant};

fn preset() -> GamePreset {
    GamePreset {
        format: FormatId::Custom,
        seed: 7,
        house_rules: HouseRules::default(),
        seats: Vec::new(),
        prints: Vec::new(),
        modifiers: Vec::new(),
        rules: RulesMetadata::default(),
    }
}

fn identity(variant: Variant) -> Identity {
    Identity::native(
        variant,
        baylee_build::short(),
        baylee_build::COMMIT,
        u32::from(AIProfile::GENERATION),
    )
}

/// A running duel of a person and a seat bridge its host seated, with what
/// a row holds set to something other than its default.
fn running() -> LobbyGame {
    let mut me = LobbySeat::open(0);
    me.account_id = Some("0190a000-0000-7000-8000-000000000001".into());
    me.seat_token_hash = Some("aa".repeat(32));
    me.central_session = Some(vec![1, 2, 3]);
    me.deck_name = "Mine".into();
    me.team = Some(1);
    me.joined_seq = Some(0);
    let mut bridge = LobbySeat::open(1);
    bridge.delegate = Some(Delegate {
        mcp: false,
        by: "0190a000-0000-7000-8000-000000000001".into(),
        name: "LLM-Test".into(),
        ready: true,
        reported: false,
    });
    bridge.seat_token_hash = Some("bb".repeat(32));
    bridge.participation_ended = true;
    bridge.kind = SeatKind::Human;
    let mut game = LobbyGame::playing(
        "0190a000-0000-7000-8000-0000000000aa".into(),
        vec![me, bridge],
        preset(),
        100,
    );
    game.host = Some("0190a000-0000-7000-8000-000000000001".into());
    game.name = "Evening".into();
    game.rules = crate::lobby::rules::RoomRules::of_pair(Some("commander".into()), None);
    game.allow_spectators = false;
    game.password_hash = Some("cc".repeat(32));
    game.next_seq = 2;
    game.execution = Some(identity(Variant::StandardLoops));
    game
}

/// The shape a row is written in. Whoever changes this text changes what
/// the next build reads back, so it moves only with [`VERSION`].
#[test]
fn the_row_keeps_its_shape() {
    assert_eq!(VERSION, 1);
    let row = Row::of(&running()).expect("a running casual game is kept");
    let text = serde_json::to_string(&row).unwrap();
    assert_eq!(
        text,
        concat!(
            r#"{"host":"0190a000-0000-7000-8000-000000000001","name":"Evening","#,
            r#""format":"commander","list":null,"setup":{"starting_life":40,"free_mulligans":1,"seats":[]},"#,
            r#""allow_spectators":false,"#,
            r#""password_hash":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","#,
            r#""created_at":100,"started_at":100,"next_seq":2,"parent":null,"seats":["#,
            r#"{"kind":"human","ai":null,"account":"0190a000-0000-7000-8000-000000000001","#,
            r#""token_hash":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
            r#""session":"AQID","participation_ended":false,"deck_name":"Mine","deck":null,"#,
            r#""team":1,"joined_seq":0,"delegate":null,"hosted":null},"#,
            r#"{"kind":"human","ai":null,"account":null,"#,
            r#""token_hash":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
            r#""session":null,"participation_ended":true,"deck_name":"","deck":null,"#,
            r#""team":null,"joined_seq":null,"#,
            r#""delegate":{"by":"0190a000-0000-7000-8000-000000000001","name":"LLM-Test","ready":true,"reported":false},"#,
            r#""hosted":null}]}"#,
        )
    );
}

/// Read back, a row is the game it was written from: the same row again,
/// running, waiting for its engine on the artifact its record names.
#[test]
fn a_row_read_back_is_the_game_it_was() {
    let game = running();
    let row = Row::of(&game).unwrap();
    let text = serde_json::to_string(&row).unwrap();
    let read: Row = serde_json::from_str(&text).unwrap();
    let again = read.game(game.id.clone(), preset(), identity(Variant::StandardLoops));
    assert_eq!(Row::of(&again), Some(row));
    assert_eq!(again.state, LobbyState::Playing);
    assert!(again.restored(), "it waits to be resumed");
    assert!(again.engine.is_none() && again.agent_id.is_none());
    assert_eq!(
        again.seats[0].central_session.as_deref(),
        Some(&[1, 2, 3][..])
    );
    assert_eq!(again.preset.as_ref().map(|p| p.seed), Some(7));
}

#[test]
fn a_restart_keeps_the_room_switches_and_the_exact_planar_deck() {
    let mut game = running();
    game.setup.modes = baylee_core::preset::TableModes::supported();
    let deck = baylee_cards::decks::from_lines("woods", &["60 Forest".into()], &[], &[]).unwrap();
    let mut played = baylee_cards::decks::preset_for(7, &deck, &deck);
    baylee_cards::decks::apply_room_setup(&mut played, &game.setup).unwrap();
    let row = Row::of(&game).unwrap();
    let read: Row = serde_json::from_slice(&serde_json::to_vec(&row).unwrap()).unwrap();
    let again = read.game(
        game.id.clone(),
        played.clone(),
        identity(Variant::StandardLoops),
    );
    assert_eq!(again.setup.modes, game.setup.modes);
    assert_eq!(
        again.house_rules.planar_deck,
        played.house_rules.planar_deck
    );
    assert!(again.restored());
}

#[test]
fn a_restored_mcp_chair_retires_its_old_capability_and_keeps_its_label() {
    let mut game = running();
    game.seats[1].delegate.as_mut().unwrap().name = "LLM-MCP-P2".into();
    let legacy =
        Row::of(&game)
            .unwrap()
            .game(game.id.clone(), preset(), identity(Variant::StandardLoops));
    assert!(
        legacy.seats[1].seat_token_hash.is_some(),
        "a historic bridge keeps its capability"
    );
    game.seats[1].delegate.as_mut().unwrap().mcp = true;
    let row = Row::of(&game).unwrap();
    let again = row.game(game.id, preset(), identity(Variant::StandardLoops));
    let chair = &again.seats[1];
    assert!(chair.seat_token_hash.is_none());
    assert!(chair.mcp_retirement.is_none());
    let delegate = chair.delegate.as_ref().unwrap();
    assert_eq!(delegate.name, "LLM-MCP-P2");
    assert!(!delegate.ready);
    assert!(crate::chair::retired_mcp(chair).is_some());
}

/// A ranked game this gateway plays alone comes back bound to its match, and
/// its chairs are no accounts a start could find deleted.
#[test]
fn a_ranked_games_row_names_its_match_and_no_account() {
    let id = uuid::Uuid::now_v7();
    let mut game = running();
    game.ranked = Some(crate::ranked::Binding::single_host(id));
    game.engine_link = baylee_protocol::RESUMING_RANKED_LINK - 1;
    assert_eq!(Row::of(&game), None, "its engine could not go on with it");
    game.engine_link = baylee_protocol::RESUMING_RANKED_LINK;
    let row = Row::of(&game).expect("a ranked game of one host is kept");
    assert!(row.accounts().is_empty());
    let text = serde_json::to_string(&row).unwrap();
    let read: Row = serde_json::from_str(&text).unwrap();
    let again = read.game(game.id.clone(), preset(), identity(Variant::StandardLoops));
    assert_eq!(again.ranked.map(|binding| binding.id), Some(id));
    assert_eq!(Row::of(&again), Some(row));
    game.ranked = Some(crate::ranked::Binding::mirrored(id, true));
    assert_eq!(Row::of(&game), None, "Central brings a mirrored match back");
}

/// What a restart waits for: never for a casual game that comes back, for a
/// mirrored match only while its other host is away, for one played here alone
/// until it is over, and for the host's own turn. The third keeps new ranked
/// matches away, as a game does that would end.
#[test]
fn a_restart_waits_for_a_mirrored_match_only_while_it_has_one_host() {
    use super::Restart;
    use crate::ranked::Binding;
    let id = uuid::Uuid::now_v7();
    let told = |binding: Option<Binding>, waits: Option<&'static str>| {
        let mut lobby = crate::lobby::Lobby::default();
        let mut game = running();
        game.seats[1].delegate = None;
        game.ranked = binding;
        game.engine = Some(tokio::sync::mpsc::unbounded_channel().0);
        game.engine_link = baylee_protocol::ENGINE_LINK;
        lobby.games.insert(game.id.clone(), game);
        let restart = Restart::of(&lobby, waits);
        (restart.holds(1), restart.ends(1), restart.kept)
    };
    assert_eq!(told(None, None), (None, None, 1));
    // It comes back, but a match that counts is not torn in the middle, and
    // no further one is offered that would hold the release up again.
    let (holds, ends, kept) = told(Some(Binding::single_host(id)), None);
    assert!(holds.unwrap().contains("on this gateway alone"));
    assert_eq!((ends.is_some(), kept), (true, 1));
    assert_eq!(
        told(Some(Binding::mirrored(id, true)), None),
        (None, None, 1)
    );
    let (holds, ends, kept) = told(Some(Binding::mirrored(id, false)), None);
    assert!(holds.unwrap().contains("their other host"));
    assert_eq!((ends, kept), (None, 0));
    let (holds, ends, _) = told(Some(Binding::mirrored(id, true)), Some("a turn"));
    assert_eq!((holds.as_deref(), ends), (Some("a turn"), None));
}

/// A ranked match begun beside a table with a language model is waited for no
/// longer than that is.
#[test]
fn a_language_model_waits_its_turn_and_keeps_no_ranked_match_away() {
    use super::Restart;
    let mut lobby = crate::lobby::Lobby::default();
    let mut bridged = running();
    bridged.engine = Some(tokio::sync::mpsc::unbounded_channel().0);
    bridged.engine_link = baylee_protocol::ENGINE_LINK;
    lobby.games.insert(bridged.id.clone(), bridged);
    let restart = Restart::of(&lobby, None);
    assert!(restart.holds(1).unwrap().contains("a language model"));
    assert_eq!(restart.ends(1), None);
}

/// What holds a newer release up, and is not opened any more once that one has
/// waited long: never a table of people or the house.
#[test]
fn a_table_that_is_kept_never_holds_an_update_up() {
    use super::holds_an_update_up;
    let mut plain = running();
    plain.seats[1].delegate = None;
    assert!(!holds_an_update_up(&plain));
    // Before an engine was picked for it, which is when it is asked.
    plain.execution = None;
    plain.state = LobbyState::Playing;
    assert!(!holds_an_update_up(&plain));
    assert!(holds_an_update_up(&running()), "a seat bridge");
    let mut tower = running();
    tower.seats[1].delegate = None;
    tower.execution = Some(identity(Variant::Tower));
    assert!(holds_an_update_up(&tower));
    let mut challenge = running();
    challenge.seats[1].delegate = None;
    challenge.challenge_task = Some([1; 16]);
    assert!(holds_an_update_up(&challenge));
}

/// What a table reads before an update is known to the client, which says it
/// in the player's language, and fits on one line of the administration.
#[test]
fn a_client_has_words_for_what_a_table_hears_before_an_update() {
    use baylee_client_core::i18n::{Lang, known_server_message};
    for said in [super::ENDS, super::PAUSES] {
        assert!(known_server_message(Lang::De, said).is_some(), "{said}");
        assert!(said.chars().count() <= 200);
    }
}

/// Only a running game is kept, casual or ranked: not a waiting room, not a
/// game that is over, not a Tower run or a challenge, and not a game whose
/// record stopped being stored.
#[test]
fn only_a_running_game_is_kept() {
    assert!(keepable(&running()));
    let mut waiting = running();
    waiting.state = LobbyState::Waiting;
    let mut over = running();
    over.finish(200);
    let mut tower = running();
    tower.execution = Some(identity(Variant::Tower));
    let mut challenge = running();
    challenge.challenge = Some([1; 16]);
    let mut cut = running();
    cut.kept = Kept::Cut;
    let mut unordered = running();
    unordered.execution = None;
    for (what, game) in [
        ("a waiting room", waiting),
        ("a game that is over", over),
        ("a Tower run", tower),
        ("a challenge", challenge),
        ("a cut record", cut),
        ("a game with no engine ordered", unordered),
    ] {
        assert!(!keepable(&game), "{what}");
        assert_eq!(Row::of(&game), None, "{what}");
    }
}

/// A set comes back with the deck that was drawn from it, so the rematch of
/// a game that outlived a restart draws again. A chair without one writes no
/// word of it ([`the_row_keeps_its_shape`]).
#[test]
fn a_chairs_set_is_kept_beside_the_deck_it_was_dealt() {
    let mut game = running();
    let deck = |name: &str| crate::store::Deck {
        id: name.into(),
        account_id: "host".into(),
        kind: "account".into(),
        name: name.into(),
        format: "freeform".into(),
        description: None,
        origin: None,
        version: 1,
        cards: vec!["60 Forest".into()],
        sideboard: Vec::new(),
        commanders: Vec::new(),
        sleeve: None,
        playmat: None,
        updated_at: 0,
        offered: true,
    };
    game.seats[1].give_set(vec![deck("a"), deck("b")]);
    game.deal(&game.draw_decks(|_| 1));
    let mut row = Row::of(&game).unwrap();
    assert!(row.accounts().iter().any(|id| id == "host"));
    let text = serde_json::to_string(&row).unwrap();
    let mut read: Row = serde_json::from_str(&text).unwrap();
    // Asked every few seconds under the lobby's lock: it shares the set's
    // text with the table and knows it by a digest made once.
    assert!(std::ptr::eq(
        &raw const *row.seats[1].pool[0],
        &raw const *game.seats[1].pool[0].deck
    ));
    let digest = row.digest().unwrap();
    assert_eq!(read.digest().unwrap(), digest);
    assert_eq!(serde_json::to_string(&row).unwrap(), text, "and is whole");
    let mut other = deck("b");
    other.cards = vec!["60 Island".into()];
    let mut edited = row.clone();
    edited.seats[1].pool[1] = other.into();
    assert_ne!(edited.digest().unwrap(), digest);
    let again = read.game(game.id.clone(), preset(), identity(Variant::StandardLoops));
    assert_eq!(Row::of(&again), Some(row));
    assert_eq!(again.seats[1].deck.as_ref().unwrap().name, "b");
    let next = LobbyGame::rematch_of(&again, "next".into(), 1);
    assert_eq!(next.seats[1].pool.len(), 2);
    assert!(next.seats[1].deck.is_none());
}

/// A row of a later shape is not read as this one.
#[test]
fn a_row_with_a_field_this_build_does_not_know_is_not_read() {
    let mut text = serde_json::to_string(&Row::of(&running()).unwrap()).unwrap();
    text.insert_str(1, r#""later":1,"#);
    assert!(serde_json::from_str::<Row>(&text).is_err());
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write as _;
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(bytes).unwrap();
    gz.finish().unwrap()
}

/// The header a resumed game takes its preset and its engine from is the
/// record's first line, read from its first piece alone.
#[test]
fn the_header_is_read_from_the_first_piece() {
    let execution = identity(Variant::StandardLoops);
    let line = serde_json::json!({
        "kind": "header",
        "record": 1,
        "build": baylee_build::short(),
        "preset": preset(),
        "hash": "00",
        "execution": execution,
    });
    let mut record = serde_json::to_vec(&line).unwrap();
    record.extend_from_slice(b"\n{\"kind\":\"input\"}\n");
    let header = header_of(&gzip(&record)).unwrap();
    let preset: baylee_core::preset::GamePreset =
        serde_json::from_str(header.preset.get()).unwrap();
    assert_eq!(preset.seed, 7);
    assert_eq!(
        header.preset.get(),
        serde_json::to_string(&line["preset"]).unwrap(),
        "the preset is kept as the engine wrote it, to be sent back to it unchanged"
    );
    assert_eq!(header.execution, Some(execution));

    let cut = serde_json::to_vec(&line).unwrap();
    assert!(
        header_of(&gzip(&cut)).is_err(),
        "a header with no line end is cut off"
    );
    assert!(header_of(b"not gzip").is_err());
    assert!(
        header_of(&gzip(b"{\"kind\":\"input\"}\n")).is_err(),
        "a record must begin with its header"
    );
}
