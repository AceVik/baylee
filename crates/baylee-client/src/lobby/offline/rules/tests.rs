//! An offline room keeps its host's rules as a gateway's does.
use super::super::{Offline, ROOM};
use baylee_cardtext::{BansFrom, FormatPick, RulesPick};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::{GameMode, GameQuery, GameSummary, LobbyEvent, LobbyRequest};

fn room() -> Offline {
    let mut offline = Offline::without_a_file();
    let LobbyEvent::DeckSaved { .. } = offline.ask(LobbyRequest::SaveDeck {
        deck_id: None,
        name: "Ringed".into(),
        cards: vec!["59 Forest".into(), "1 Sol Ring".into()],
        sideboard: Vec::new(),
        commanders: Vec::new(),
        format: Some("highlander".into()),
    }) else {
        panic!("the deck is kept");
    };
    let LobbyEvent::Decks(decks) = offline.ask(LobbyRequest::ListDecks) else {
        panic!("decks");
    };
    let deck = decks.iter().find(|deck| deck.name == "Ringed");
    let opened = offline.ask(LobbyRequest::CreateGame {
        deck_id: deck.expect("listed").id.clone(),
        mode: GameMode::Open,
        chairs: 2,
        name: "Ours".into(),
        password: String::new(),
        clock: None,
        ai: None,
        spectators: true,
    });
    assert!(!matches!(opened, LobbyEvent::Failed(_)), "{opened:?}");
    offline
}

fn rule(offline: &mut Offline, rules: RulesPick) -> LobbyEvent {
    offline.ask(LobbyRequest::ChooseRoomRules {
        game_id: ROOM.into(),
        rules,
    })
}

fn listed(offline: &mut Offline) -> GameSummary {
    let LobbyEvent::Games(listing) = offline.ask(LobbyRequest::ListGames(GameQuery::default()))
    else {
        panic!("a listing");
    };
    listing.games[0].clone()
}

fn admitting(format: &str, strict: bool) -> RulesPick {
    RulesPick {
        formats: vec![FormatPick {
            format: format.into(),
            ..FormatPick::default()
        }],
        strict,
        ..RulesPick::default()
    }
}

/// Fifty-nine Forests and a ring are no Highlander deck: one that only warns
/// lets it play, one that must be kept does not start and says why.
#[test]
fn a_strict_room_does_not_start_with_a_deck_that_breaks_it() {
    let mut offline = room();
    assert_eq!(
        rule(&mut offline, admitting("highlander", false)),
        LobbyEvent::Moved
    );
    let warned = listed(&mut offline);
    let warning = warned.seats[0].deck_warning.as_ref().expect("a warning");
    assert_eq!(warning.format, "highlander");
    assert!(!warning.problems.is_empty());
    assert!(!warned.seats[0].off_list);

    assert_eq!(
        rule(&mut offline, admitting("highlander", true)),
        LobbyEvent::Moved
    );
    let held = listed(&mut offline);
    assert!(held.seats[0].off_list && !held.startable);
    assert!(held.rules.all().strict);
    let LobbyEvent::Failed(why) = offline.ask(LobbyRequest::StartGame {
        game_id: ROOM.into(),
    }) else {
        panic!("it started");
    };
    assert!(
        why.contains(Phrase::RulesRefusedAdvice.text(Lang::En)),
        "{why}"
    );
}

/// A list lives on a gateway; the choice before it stays.
#[test]
fn an_offline_room_takes_no_list() {
    let mut offline = room();
    rule(&mut offline, admitting("highlander", false));
    let mut own = admitting("modern", true);
    own.bans = BansFrom::List;
    own.list_id = Some("h".into());
    assert!(matches!(rule(&mut offline, own), LobbyEvent::Failed(_)));
    assert_eq!(
        listed(&mut offline).rules.all().formats[0].format,
        "highlander"
    );
}
