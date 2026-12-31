//! Several decks for an AI's chair, pressed the way a player does: the
//! picker, the chair, the memory for the next table, and an older server.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::lobby::deck_picker::DeckPickerPress;
use crate::lobby::offline::Offline;
use crate::lobby::room::RoomPress;
use crate::lobby::room::aidecks::{self, Group, Press as Pick, Shelf};
use baylee_cardtext::{DeckRefusal, Problem};
use baylee_client_core::lobby::library::{self, HouseDeck};
use baylee_client_core::lobby::{
    DeckLegality, GameMode, LobbyRequest, Reading, ShelfVerdict, Support, TableDecks,
};

const DECKS: [(&str, &str, &str, &str); 3] = [
    ("a", "Forests", "Forest", "Marwyn, the Nurturer"),
    ("b", "Islands", "Island", "Talrand, Sky Summoner"),
    ("c", "Swamps", "Swamp", "Drana, Kalastria Bloodchief"),
];

/// A local table of four whose chairs 1 to 3 the house plays.
fn room() -> App {
    let mut app = headless();
    sized(&mut app, 1400.0);
    app.world_mut().resource_mut::<LobbyState>().offline = Some(Offline::holding(&DECKS));
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    settled(&mut app);
    app
}

fn settled(app: &mut App) {
    for _ in 0..8 {
        app.update();
    }
}

fn state(app: &App) -> &LobbyState {
    app.world().resource::<LobbyState>()
}

fn ai(press: Pick) -> Press {
    Press::Room(RoomPress::AiDecks(press))
}

fn tap_ai(app: &mut App, press: Pick) {
    tap_control(app, &format!("{press:?}"), |p| *p == ai(press));
    settled(app);
}

/// Where the deck of this name stands among the player's own.
fn own(app: &App, name: &str) -> usize {
    let decks = state(app).lobby.decks();
    decks.iter().position(|deck| deck.name == name).unwrap()
}

fn deck_id(app: &App, name: &str) -> String {
    state(app).lobby.decks()[own(app, name)].id.clone()
}

fn pick_own(app: &mut App, name: &str) {
    let at = own(app, name);
    tap_ai(app, Pick::Pick(Shelf::Mine, at));
}

fn names(app: &App, seat: u32) -> Vec<String> {
    let lobby = &state(app).lobby;
    let game = lobby.games()[0].id.clone();
    let decks = lobby.chair_decks(&game, seat).iter();
    decks.map(|deck| deck.name.clone()).collect()
}

#[test]
fn several_decks_are_chosen_in_one_sheet_and_stand_on_the_chair() {
    let mut app = room();
    assert_eq!(state(&app).lobby.several_decks(), Support::Yes);
    tap_ai(&mut app, Pick::Open(1, true));
    let use_them = ai(Pick::Use);
    assert!(!presses(&mut app).contains(&use_them), "nothing chosen yet");
    pick_own(&mut app, "Forests");
    pick_own(&mut app, "Islands");
    pick_own(&mut app, "Swamps");
    pick_own(&mut app, "Islands");
    assert!(names(&app, 1).is_empty(), "nothing is sent while choosing");
    pick_own(&mut app, "Islands");
    tap_ai(&mut app, Pick::Use);
    assert_eq!(state(&app).room_deck_seat, None, "the sheet is done");
    assert_eq!(names(&app, 1), ["Forests", "Swamps", "Islands"]);
    let said = labels(&mut app);
    assert!(said.iter().any(|l| l == "One of 3 decks"), "{said:?}");
    assert!(names(&app, 2).is_empty(), "the other chairs keep theirs");
}

#[test]
fn one_fixed_deck_and_the_several_before_it_are_one_press_away() {
    let mut app = room();
    tap_ai(&mut app, Pick::Open(1, true));
    pick_own(&mut app, "Forests");
    pick_own(&mut app, "Islands");
    tap_ai(&mut app, Pick::Use);

    tap_ai(&mut app, Pick::Open(1, false));
    let (index, at) = (0, own(&app, "Swamps"));
    tap_control(&mut app, "one deck", |p| {
        *p == Press::Room(RoomPress::RoomDeck(index, 1, at))
    });
    settled(&mut app);
    assert_eq!(names(&app, 1), ["Swamps"], "a click takes the deck");
    assert_eq!(state(&app).room_deck_seat, None);

    tap_ai(&mut app, Pick::Again(1));
    assert_eq!(names(&app, 1), ["Forests", "Islands"]);
}

#[test]
fn an_ai_brings_its_last_decks_to_the_next_table_until_told_otherwise() {
    let mut app = room();
    // The three chairs are played by the same AI: what one is given by hand
    // is nobody else's at this table, whose chairs were looked up already.
    tap_ai(&mut app, Pick::Open(1, true));
    pick_own(&mut app, "Forests");
    pick_own(&mut app, "Islands");
    tap_ai(&mut app, Pick::Use);
    assert!(names(&app, 2).is_empty());

    again(&mut app);
    for seat in 1..4 {
        assert_eq!(names(&app, seat), ["Forests", "Islands"], "chair {seat}");
    }
    // Its own deck again, by hand: this table keeps that.
    press(&mut app, Press::Room(RoomPress::RoomDeckPicker(1)));
    settled(&mut app);
    tap_ai(&mut app, Pick::Own);
    assert!(names(&app, 1).is_empty());
    settled(&mut app);
    assert!(names(&app, 1).is_empty(), "nothing puts them back");

    // Switched off, nothing is kept and nothing comes along.
    press(&mut app, Press::Room(RoomPress::RoomDeckPicker(2)));
    settled(&mut app);
    tap_ai(&mut app, Pick::Remember(false));
    press(&mut app, ai(Pick::Close));
    settled(&mut app);
    again(&mut app);
    for seat in 1..4 {
        assert!(names(&app, seat).is_empty(), "chair {seat}");
    }
}

/// Leaves the table and opens another.
fn again(app: &mut App) {
    press(app, Press::Room(RoomPress::LeaveTable(0)));
    settled(app);
    if state(app).confirmation.is_some() {
        press(app, Press::Shared(SharedPress::ConfirmDestructive));
        settled(app);
    }
    assert!(state(app).lobby.awaiting().is_none());
    open_a_table(app);
    settled(app);
}

#[test]
fn a_full_choice_takes_no_more_and_gives_one_back() {
    let mut app = room();
    tap_ai(&mut app, Pick::Open(1, true));
    let most = state(&app).lobby.most_decks();
    let filler: Vec<String> = (2..most).map(|n| format!("gone-{n}")).collect();
    pick_own(&mut app, "Forests");
    pick_own(&mut app, "Islands");
    let swamps = ai(Pick::Pick(Shelf::Mine, own(&app, "Swamps")));
    assert!(presses(&mut app).contains(&swamps), "there is room for it");
    app.world_mut()
        .resource_mut::<LobbyState>()
        .ai_decks
        .choose_for_test(&filler);
    settled(&mut app);
    let islands = ai(Pick::Pick(Shelf::Mine, own(&app, "Islands")));
    let live = presses(&mut app);
    assert!(!live.contains(&swamps), "no thirteenth deck");
    assert!(live.contains(&islands), "one chosen can be put back");
    pick_own(&mut app, "Islands");
    pick_own(&mut app, "Swamps");
    let chosen = state(&app).ai_decks.chosen_for_test();
    assert_eq!(
        (chosen.len(), chosen.last()),
        (most, Some(&deck_id(&app, "Swamps")))
    );
}

#[test]
fn the_groups_and_the_search_narrow_what_is_listed() {
    let mut app = room();
    tap_ai(&mut app, Pick::Open(1, true));
    let mine = |app: &mut App| {
        let own = |p: &&Press| {
            matches!(
                p,
                Press::Room(RoomPress::AiDecks(Pick::Pick(Shelf::Mine, _)))
            )
        };
        presses(app).iter().filter(own).count()
    };
    let shared = |app: &mut App| {
        let house = |p: &&Press| {
            matches!(
                p,
                Press::Room(RoomPress::AiDecks(Pick::Pick(Shelf::Shared, _)))
            )
        };
        presses(app).iter().filter(house).count()
    };
    assert_eq!((mine(&mut app), shared(&mut app)), (3, 2));
    tap_ai(&mut app, Pick::Group(Group::Mine));
    assert_eq!((mine(&mut app), shared(&mut app)), (3, 0));
    tap_ai(&mut app, Pick::Group(Group::House));
    assert_eq!((mine(&mut app), shared(&mut app)), (0, 2));
    tap_ai(&mut app, Pick::Group(Group::All));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::DeckSearch, "Swamp");
    settled(&mut app);
    assert_eq!((mine(&mut app), shared(&mut app)), (1, 0));
    press(&mut app, Press::DeckPicker(DeckPickerPress::ClearFilters));
    settled(&mut app);
    assert_eq!((mine(&mut app), shared(&mut app)), (3, 2));
}

/// Both decks of the house carry a sideboard, and a Commander table has none:
/// an AI may be given them, so their tiles do not call them illegal.
#[test]
fn a_house_deck_an_ai_may_play_says_that_its_sideboard_stays_out() {
    let mut app = room();
    tap_ai(&mut app, Pick::Open(1, true));
    tap_ai(&mut app, Pick::Group(Group::House));
    let mut shown = |phrase: Phrase| {
        let lang = state(&app).lobby.lang();
        let world = app.world_mut();
        let mut texts = world.query::<&Text>();
        let said = texts.iter(world).filter(|text| text.0 == phrase.text(lang));
        said.count()
    };
    assert_eq!(shown(Phrase::AiDecksNoSideboard), 2);
    assert_eq!(shown(Phrase::DeckTileIllegal), 0);
}

/// Room "old" of a gateway that answers the question for its decks with
/// `reading`: the player in chair 0, the house in chair 1.
fn hosted(app: &mut App, reading: Reading) {
    stocked(app);
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    signed_in_as(&mut lobby, "Host#0001");
    let decks = both().map(|id| DeckSummary {
        name: name_of(&id).into(),
        id,
        ..Default::default()
    });
    lobby.lobby.apply(LobbyEvent::Decks(decks.to_vec()));
    let _ = lobby.lobby.host(GameMode::Open);
    lobby.lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "old".into(),
        seat: 0,
        seat_token: "seat".into(),
        local: false,
    }));
    lobby
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: "old".into(),
            state: "waiting".into(),
            yours: true,
            seats: vec![
                GameSeat {
                    you: true,
                    host: true,
                    taken: true,
                    deck: "one".into(),
                    ..Default::default()
                },
                GameSeat {
                    seat: 1,
                    kind: baylee_client_core::lobby::SeatKind::Ai,
                    ai: Some("steady".into()),
                    deck: "Victory".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }])));
    lobby.lobby.apply(LobbyEvent::HostedProfiles(Vec::new()));
    assert!(lobby.lobby.read_chair_decks().is_some());
    lobby.lobby.apply(LobbyEvent::ChairDecks(reading));
    assert!(!lobby.lobby.busy());
}

/// The list a table that moved is asked for, unchanged.
fn relisted(state: &mut LobbyState) {
    let games = state.lobby.games().to_vec();
    state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
    assert!(!state.lobby.busy());
}

fn signed_in_as(state: &mut LobbyState, handle: &str) {
    state.lobby.set_me(baylee_client_core::lobby::strips::Me {
        handle: handle.into(),
        guest: false,
    });
}

fn both() -> [String; 2] {
    ["one".to_owned(), "two".to_owned()]
}

fn name_of(id: &str) -> &'static str {
    if id == "one" { "Lanterns" } else { "Rivers" }
}

/// The one deck a chair is given the way every server knows.
fn the_old_way(request: Option<LobbyRequest>) -> String {
    let Some(LobbyRequest::SetSeat {
        seat: 1,
        deck_id: Some(id),
        ..
    }) = request
    else {
        panic!("one deck the old way: {request:?}");
    };
    assert!(both().contains(&id));
    id
}

#[test]
fn an_older_server_gets_one_deck_drawn_here_and_the_chair_says_so() {
    let mut app = headless();
    sized(&mut app, 1400.0);
    hosted(&mut app, Reading::Unsupported);
    let said = |app: &mut App, id: &str| {
        let words = Phrase::AiDecksDrawnNow.fill(Lang::En, &[name_of(id)]);
        labels(app).contains(&words)
    };
    settled(&mut app);
    assert!(both().iter().all(|id| !said(&mut app, id)));
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    assert_eq!(lobby.lobby.several_decks(), Support::No);
    let id = the_old_way(aidecks::chosen(&mut lobby, 1, &both()));
    lobby.lobby.apply(LobbyEvent::Moved);
    relisted(&mut lobby);
    assert_eq!(aidecks::next(&mut lobby), None);
    settled(&mut app);
    assert!(said(&mut app, &id), "{:?}", labels(&mut app));

    // Drawn, and not the first of them each time.
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    let mut drawn = std::collections::BTreeSet::new();
    for _ in 0..64 {
        drawn.insert(the_old_way(aidecks::chosen(&mut lobby, 1, &both())));
        lobby.lobby.apply(LobbyEvent::Failed("no".into()));
        assert_eq!(aidecks::next(&mut lobby), None);
    }
    assert_eq!(drawn, both().into());
}

/// An older server has no way to take a chair's deck back, so the sheet
/// does not offer it there.
#[test]
fn the_ais_own_deck_is_only_offered_where_the_server_can_give_it_back() {
    for (reading, offered) in [
        (Reading::Table(TableDecks::default()), true),
        (Reading::Unsupported, false),
    ] {
        let mut app = headless();
        sized(&mut app, 1400.0);
        hosted(&mut app, reading);
        settled(&mut app);
        tap_ai(&mut app, Pick::Open(1, true));
        let found = presses(&mut app);
        assert!(found.contains(&ai(Pick::Several(false))), "{found:?}");
        assert_eq!(found.contains(&ai(Pick::Own)), offered);
    }
}

/// The question was not answered, so the set goes out as one; the server
/// then turns out not to know sets, and the press still has its effect.
#[test]
fn a_server_that_turns_out_to_be_older_is_given_one_of_the_decks_after_all() {
    let mut app = headless();
    hosted(&mut app, Reading::Unread);
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    let first = aidecks::chosen(&mut lobby, 1, &both());
    assert!(matches!(first, Some(LobbyRequest::SetChairDecks { .. })));
    lobby
        .lobby
        .apply(LobbyEvent::ChairDecks(Reading::Unsupported));
    let id = the_old_way(aidecks::next(&mut lobby));
    assert_eq!(lobby.ai_decks.drawn("old", 1), Some(name_of(&id)));
    // Refused that one too, it is not asked again: the player reads why and
    // the chair says nothing of a deck it has not.
    lobby
        .lobby
        .apply(LobbyEvent::Failed("not that deck".into()));
    for _ in 0..3 {
        assert_eq!(aidecks::next(&mut lobby), None);
    }
    assert!(!lobby.lobby.busy());
    assert_eq!(lobby.lobby.status(), "not that deck");
    assert_eq!(lobby.ai_decks.drawn("old", 1), None);
}

/// The picker is done when the table has the decks. Refused, it stays open
/// with the choice and says why.
#[test]
fn a_refused_choice_stays_in_the_open_picker_with_the_reason() {
    let mut app = headless();
    sized(&mut app, 1400.0);
    hosted(&mut app, Reading::Table(TableDecks::default()));
    settled(&mut app);
    tap_ai(&mut app, Pick::Open(1, true));
    let answer = |app: &mut App, answer: LobbyEvent| {
        let mut lobby = app.world_mut().resource_mut::<LobbyState>();
        let decks = lobby.ai_decks.chosen_for_test().to_vec();
        assert_eq!(decks, both());
        let sent = aidecks::chosen(&mut lobby, 1, &decks);
        assert!(matches!(sent, Some(LobbyRequest::SetChairDecks { .. })));
        assert_eq!(lobby.room_deck_seat, Some(1), "open until it is answered");
        lobby.lobby.apply(answer);
        if lobby.lobby.busy() {
            relisted(&mut lobby);
        }
        // What the chair has now is read again; the test answers.
        let read = aidecks::next(&mut lobby);
        assert!(matches!(read, Some(LobbyRequest::LoadChairDecks { .. })));
        let table = Reading::Table(TableDecks::default());
        lobby.lobby.apply(LobbyEvent::ChairDecks(table));
        settled(app);
        labels(app)
    };
    app.world_mut()
        .resource_mut::<LobbyState>()
        .ai_decks
        .choose_for_test(&both());
    let said = answer(&mut app, LobbyEvent::Failed("not these decks".into()));
    assert!(
        said.iter().any(|label| label.contains("not these decks")),
        "{said:?}"
    );
    assert_eq!(state(&app).room_deck_seat, Some(1));
    answer(&mut app, LobbyEvent::Moved);
    assert_eq!(state(&app).room_deck_seat, None);
}

/// Decks of the server's shelf that were chosen before it was known that it
/// cannot give them to an AI: nothing is sent without them unasked.
#[test]
fn a_shared_deck_an_older_server_cannot_give_an_ai_is_named_and_not_dropped() {
    let mut app = headless();
    hosted(&mut app, Reading::Unread);
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    let decks = ["one".to_owned(), "shelf".to_owned()];
    let sent = aidecks::chosen(&mut lobby, 1, &decks);
    assert!(matches!(sent, Some(LobbyRequest::SetChairDecks { .. })));
    lobby
        .lobby
        .apply(LobbyEvent::ChairDecks(Reading::Unsupported));
    assert_eq!(aidecks::next(&mut lobby), None);
    let why = Phrase::AiDecksOnlyYours.text(lobby.lobby.lang());
    assert_eq!(lobby.lobby.status(), why);
    assert_eq!(lobby.ai_decks.chosen_for_test(), ["one"], "the rest stands");
    assert!(!lobby.lobby.busy());
}

/// Two people of one device and one server have two memories, and before the
/// server has said who is signed in there is none.
#[test]
fn what_an_ai_played_is_remembered_for_the_account_and_not_for_the_device() {
    let mut app = headless();
    hosted(&mut app, Reading::Table(TableDecks::default()));
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    assert_eq!(aidecks::next(&mut lobby), None);
    assert!(aidecks::chosen(&mut lobby, 1, &both()).is_some());
    lobby.lobby.apply(LobbyEvent::Moved);
    let _ = aidecks::next(&mut lobby);
    let kept = |lobby: &LobbyState| {
        let game = &lobby.lobby.games()[0];
        aidecks::last_several(lobby, game, &game.seats[1])
    };
    assert_eq!(kept(&lobby), both());
    signed_in_as(&mut lobby, "Other#0002");
    assert!(kept(&lobby).is_empty());
    signed_in_as(&mut lobby, "");
    assert!(kept(&lobby).is_empty());
    signed_in_as(&mut lobby, "Host#0001");
    assert_eq!(kept(&lobby), both());
}

/// Only what a table took comes along to the next one: a set its list
/// refuses would else be refused at every table from now on.
#[test]
fn decks_the_table_refused_are_not_kept_for_the_next() {
    let mut app = headless();
    hosted(&mut app, Reading::Table(TableDecks::default()));
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    // The chair's own look into the memory comes first.
    assert_eq!(aidecks::next(&mut lobby), None);
    let kept = |lobby: &LobbyState| {
        let game = &lobby.lobby.games()[0];
        aidecks::last_several(lobby, game, &game.seats[1])
    };
    for (answer, keeps) in [
        (LobbyEvent::DeckRefused(DeckRefusal::default()), false),
        (LobbyEvent::Failed("no".into()), false),
        (LobbyEvent::Moved, true),
    ] {
        let sent = aidecks::chosen(&mut lobby, 1, &both());
        assert!(matches!(sent, Some(LobbyRequest::SetChairDecks { .. })));
        assert!(kept(&lobby).is_empty(), "nothing is kept before the answer");
        lobby.lobby.apply(answer.clone());
        let _ = aidecks::next(&mut lobby);
        assert_eq!(!kept(&lobby).is_empty(), keeps, "{answer:?}");
        // What the chair has now is read again after each.
        let read = Reading::Table(TableDecks::default());
        lobby.lobby.apply(LobbyEvent::ChairDecks(read));
    }
}

/// The shelf's rows carry no verdict; the table's answer does. A sideboard
/// where the format has none keeps no deck from an AI: the main deck plays.
#[test]
fn a_shared_deck_the_server_calls_illegal_is_not_offered_to_an_ai() {
    let mut app = headless();
    let against = |id: &str, problem: Problem| ShelfVerdict {
        deck_id: id.into(),
        legality: DeckLegality {
            standing: "illegal".into(),
            problems: vec![problem],
        },
    };
    let table = TableDecks {
        illegal: vec![
            against(
                "bad",
                Problem::WrongSize {
                    have: 60,
                    need: 100,
                },
            ),
            against("side", Problem::SideboardTooBig { have: 18, limit: 0 }),
        ],
        ..TableDecks::default()
    };
    hosted(&mut app, Reading::Table(table));
    let mut lobby = app.world_mut().resource_mut::<LobbyState>();
    lobby.lobby.browse_house();
    let shelf = ["good", "bad", "side"].map(|id| HouseDeck {
        id: id.into(),
        name: id.into(),
        format: "commander".into(),
        ..HouseDeck::default()
    });
    lobby
        .lobby
        .apply(LobbyEvent::Library(library::Reply::House(shelf.to_vec())));
    let mut game = lobby.lobby.games()[0].clone();
    game.seats[0].format = "commander".into();
    let refused = |id: &str| {
        let deck = aidecks::find(&lobby, id).expect("on the shelf");
        aidecks::refusal(&game, &deck, Lang::En)
    };
    assert_eq!(refused("good"), None);
    assert_eq!(refused("side"), None);
    assert_eq!(
        refused("bad").as_deref(),
        Some(Phrase::DeckTileIllegal.text(Lang::En))
    );
}

/// The routes of `docs/protocol/chairs.md` §"Several decks for an AI's
/// chair". A gateway without them answers an empty 404, which is no error
/// to anybody; one with them that says no is only not read.
#[test]
fn the_tables_decks_are_asked_for_and_an_old_gateway_is_told_apart() {
    let ask = || {
        build(
            "http://gw",
            Some("tok"),
            "en",
            LobbyRequest::LoadChairDecks {
                game_id: "g1".into(),
            },
        )
    };
    let answer = |status, body: &str| ehttp::Response {
        url: "http://gw/".into(),
        ok: status == 200,
        status,
        status_text: String::new(),
        headers: ehttp::Headers::default(),
        bytes: body.as_bytes().to_vec(),
    };
    let (http, expect) = ask();
    assert_eq!(http.method, ehttp::Method::GET);
    assert_eq!(http.url, "http://gw/lobby/games/g1/decks");
    for (status, body, old) in [
        (404, "", true),
        (404, r#"{"error":"no such game"}"#, false),
        (403, r#"{"error":"you are not at this table"}"#, false),
    ] {
        let reply = refused_reply(&answer(status, body), &expect, true, Lang::En);
        let Reply::Event(LobbyEvent::ChairDecks(read)) = reply else {
            panic!("{status} {body}: another answer");
        };
        assert_eq!(matches!(read, Reading::Unsupported), old, "{status} {body}");
        assert_eq!(matches!(read, Reading::Unread), !old, "{status} {body}");
    }
    // A set sent to a gateway without the route is no error either: one of
    // its decks is sent instead. What a gateway refuses itself is told.
    let choice = Expect::ChairChoice;
    let Reply::Event(LobbyEvent::ChairDecks(Reading::Unsupported)) =
        refused_reply(&answer(404, ""), &choice, true, Lang::En)
    else {
        panic!("a gateway without the route");
    };
    let refused = refused_reply(
        &answer(404, r#"{"error":"no such deck"}"#),
        &choice,
        true,
        Lang::En,
    );
    assert!(matches!(refused, Reply::Event(LobbyEvent::Failed(_))));
    let body = r#"{"max": 12, "chairs": [{"seat": 1, "decks": [
        {"deck_id": "d1", "name": "Forests", "format": "commander"},
        {"deck_id": null, "name": "Lent", "format": "commander"}]}]}"#;
    let LobbyEvent::ChairDecks(Reading::Table(table)) =
        decode(Lang::En, expect, &answer(200, body))
    else {
        panic!("the table's decks");
    };
    assert_eq!(table.max, 12);
    assert_eq!(table.chairs[0].decks[1].deck_id, None);
}
