use std::io::Write as _;

use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::preset::{
    DeckEntry, Finish, FormatId, HouseRules, PrintInfo, SeatCapabilities, SeatSpec,
};
use baylee_gamehost::record::{Line, RECORD_VERSION};

use super::*;

/// A chair of `controller` with these cards, the last of them its commander.
fn spec(controller: SeatController, cards: &[u32]) -> SeatSpec {
    let entry = |card: &u32| DeckEntry {
        card: CardIndex::new(*card),
        print: PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    };
    let (commander, deck) = cards.split_last().expect("cards");
    SeatSpec {
        controller,
        capabilities: SeatCapabilities::default(),
        deck: deck.iter().map(entry).collect(),
        sideboard: vec![],
        commanders: vec![entry(commander)],
        starting_life: None,
        starting_hand: None,
        starting_battlefield: vec![],
        emblems: vec![],
        team: None,
    }
}

fn header() -> Line {
    let seats = vec![
        spec(SeatController::Open, &[1, 1, 1, 2, 7]),
        spec(SeatController::Ai(AIProfile::EXPERT), &[2, 3, 8]),
    ];
    let preset = GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed: 7,
        house_rules: HouseRules::default(),
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats,
    };
    Line::Header {
        record: RECORD_VERSION,
        build: "test".into(),
        preset: Box::new(preset),
        hash: String::new(),
        seen: None,
        execution: None,
    }
}

/// An input whose action no build knows.
fn input(seat: u8, by: &str) -> String {
    format!(
        r#"{{"kind":"input","n":0,"at":0,"seat":{seat},"by":"{by}","action":"FromAnotherTime","hash":"0"}}"#
    )
}

fn connection(change: ConnectionChange) -> String {
    text(&Line::Connection {
        n: 0,
        at: 0,
        seat: 0,
        change,
        sealed: None,
    })
}

fn chair(change: ChairChange) -> String {
    text(&Line::Chair {
        n: 0,
        at: 0,
        seat: 0,
        change,
        sealed: None,
    })
}

fn text(line: &Line) -> String {
    serde_json::to_string(line).expect("a line")
}

fn end(acts: Option<Acts>) -> String {
    text(&Line::End {
        n: 9,
        at: 0,
        winners: vec![0],
        reason: "LastPlayerStanding".into(),
        turn: Some(6),
        acts: acts.map(Box::new),
    })
}

/// `lines` as the pieces an engine sends: a gzip member each.
fn packed(lines: &[String]) -> Vec<u8> {
    let mut all = Vec::new();
    for line in lines {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        writeln!(gz, "{line}").expect("written");
        all.extend(gz.finish().expect("packed"));
    }
    all
}

fn game(seated: [&str; 2], winners: &[i16]) -> Untallied {
    Untallied {
        game_id: "game".into(),
        bytes: 1,
        decided: !winners.is_empty(),
        cut_off: false,
        winners: winners.to_vec(),
        seated: seated.map(str::to_owned).to_vec(),
    }
}

#[test]
fn a_record_adds_up_to_its_chairs_and_the_cards_of_people() {
    let wait = ConnectionChange::Lost {
        wait_secs: Some(60),
    };
    let acts = Acts {
        began: Some(1),
        cast: vec![(1, 3), (3, 2)],
        used: vec![(7, 4)],
    };
    let lines = [
        text(&header()),
        input(0, "seat"),
        input(1, "house"),
        connection(wait),
        connection(ConnectionChange::Back),
        input(0, "clock"),
        connection(wait),
        chair(ChairChange::StoodIn),
        input(0, "stand_in"),
        r#"{"kind":"of_tomorrow","seat":"none"}"#.to_owned(),
        end(Some(acts)),
    ];
    let tally = add_up(&packed(&lines), &game(["person", "house"], &[0])).expect("a record");
    assert_eq!((tally.began, tally.acts), (Some(1), true));
    assert_eq!(tally.game_type.as_deref(), Some("Duel"));
    assert_eq!(tally.decks.len(), 1);
    let person = SeatTally {
        who: "person",
        name: None,
        cards: 5,
        answers: 3,
        stood_in: 1,
        clocks: 1,
        lost: 2,
        back: 1,
        sat_down: 1,
        away: true,
    };
    let house = SeatTally {
        who: "house",
        name: Some("expert".into()),
        cards: 3,
        answers: 1,
        ..SeatTally::default()
    };
    assert_eq!(tally.seats, [person, house]);
    let held = |card, cast, used| CardTally {
        card,
        decks: 1,
        decided: 1,
        won: 1,
        cast,
        used,
    };
    let of_the_house = CardTally {
        card: 3,
        cast: 2,
        ..CardTally::default()
    };
    assert_eq!(
        tally.cards,
        [held(1, 3, 0), held(2, 0, 0), of_the_house, held(7, 0, 4)]
    );
}

#[test]
fn a_record_that_was_cut_off_is_read_as_far_as_it_goes() {
    let lines = [text(&header()), input(0, "seat"), "{\"kind\":\"inp".into()];
    let mut whole = packed(&lines);
    let read = |packed: &[u8]| add_up(packed, &game(["person", "house"], &[]));
    let tally = read(&whole).expect("a record");
    assert_eq!((tally.began, tally.acts), (None, false));
    assert_eq!(tally.seats[0].answers, 1);
    assert!(
        tally
            .cards
            .iter()
            .all(|card| card.decks == 1 && card.decided == 0)
    );
    whole.truncate(whole.len() - 20);
    assert_eq!(read(&whole), Some(tally));
    assert_eq!(read(b"nothing of the kind"), None);
    assert_eq!(read(&packed(&[input(0, "seat")])), None, "no header");
    assert_eq!(read(&[]), None);
}

#[test]
fn the_store_says_who_sat_there_and_a_program_only_names_itself() {
    let mind = |kind, model: &str, level: &str| Mind {
        kind,
        provider: "somebody".into(),
        model: model.into(),
        effort: String::new(),
        level: level.into(),
    };
    let model = mind(MindKind::LlmApi, " a\u{0}model ", "");
    let house = mind(MindKind::House, "", "steady");
    let human = mind(MindKind::Human, "", "");
    let nameless = mind(MindKind::Mcp, "", "");
    let open = &SeatController::Open;
    let ai = &SeatController::Ai(AIProfile::STEADY);
    let own = &SeatController::Ai(AIProfile {
        temperature_milli: 987_654,
        ..AIProfile::STEADY
    });
    let cases = [
        ("person", open, Some(&model), "person", None),
        ("model", open, Some(&model), "model", Some("amodel")),
        ("model", open, Some(&nameless), "model", Some("somebody")),
        ("model", open, Some(&house), "model", Some("steady")),
        ("model", open, None, "model", None),
        ("house", ai, None, "house", Some("steady")),
        ("house", own, None, "house", None),
        // What the store says nothing of.
        ("", ai, None, "house", Some("steady")),
        ("", open, None, "person", None),
        ("", open, Some(&human), "person", None),
        ("", open, Some(&model), "model", Some("amodel")),
        ("", open, Some(&house), "house", Some("steady")),
    ];
    for (seated, controller, mind, who, name) in cases {
        let told = sat(seated, controller, mind);
        assert_eq!(
            (told.0, told.1.as_deref()),
            (who, name),
            "{seated:?} {mind:?}"
        );
    }
    let long = "x".repeat(MAX_NAME * 2);
    assert_eq!(named(&["", &long]).map(|name| name.len()), Some(MAX_NAME));
}
