//! The LAN party's sheet and its waiting room, over the party's ready-made
//! pages (`baylee_party_client::samples`): no socket is opened.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::lobby::lan::party::Party;
use crate::lobby::lan::{Act, Entry};
use crate::lobby::offline::Offline;
use crate::shellkit::focus::ShellField;
use baylee_client_core::lobby::{LobbyRequest, SeatKind};
use baylee_party_client::host::Order;
use baylee_party_client::room::{Ask, PartyView, Refusal, Sitter};
use baylee_party_client::{
    Code, Hosting, Inside, Lan, Over, Page, Press as Said, Standing, samples,
};

/// An offline lobby with the LAN party's sheet open.
fn offline() -> App {
    let mut app = headless();
    sized(&mut app, 1400.0);
    app.world_mut().resource_mut::<LobbyState>().offline = Some(Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    settled(&mut app);
    act(&mut app, Act::Show);
    app
}

fn settled(app: &mut App) {
    for _ in 0..8 {
        app.update();
    }
}

fn act(app: &mut App, act: Act) {
    app.world_mut()
        .resource_scope(|world, mut state: Mut<LobbyState>| {
            let mailbox = world.resource::<Mailbox>();
            crate::lobby::lan::press(act, &mut state, mailbox);
        });
    settled(app);
}

/// The same with a party that shows this page.
fn showing(page: Page) -> App {
    let mut app = offline();
    show(&mut app, page);
    app
}

fn show(app: &mut App, page: Page) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let offline = state.offline.as_mut().expect("offline");
    offline.lan = Some(Party::new(Lan::shown(page), 2));
    settled(app);
}

fn inside(inside: Inside) -> App {
    showing(Page::Inside(Box::new(inside)))
}

fn host() -> App {
    inside(samples::host(samples::small(1), samples::door()))
}

fn guest() -> App {
    inside(samples::guest(samples::small(2)))
}

fn state(app: &App) -> &LobbyState {
    app.world().resource::<LobbyState>()
}

/// What the party was asked since the last look.
fn asked(app: &mut App) -> Vec<Said> {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let party = state.offline.as_mut().and_then(|o| o.lan.as_mut());
    party.expect("there is a party").pressed()
}

fn ask(app: &mut App, request: LobbyRequest) -> LobbyEvent {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let offline = state.offline.as_mut().expect("offline");
    offline.perform(request, Lang::En)
}

fn write(app: &mut App, entry: Entry, text: &str) {
    let mut fields = app.world_mut().query::<(&mut ShellField, &Entry)>();
    let mut fields = fields.iter_mut(app.world_mut());
    let field = fields.find(|(_, of)| **of == entry);
    let (mut field, _) = field.expect("a field for it");
    field.value = text.into();
    settled(app);
}

fn says(app: &mut App, sentence: &str) -> bool {
    labels(app).iter().any(|label| label.contains(sentence))
}

/// Every state a party can be in has words of its own on the sheet, and a way
/// out of it.
#[test]
fn every_page_says_something_and_has_a_way_out() {
    let mut app = offline();
    let empty = labels(&mut app);
    for (name, page) in samples::every() {
        show(&mut app, page);
        // A game takes the sheet away with the lobby.
        act(&mut app, Act::Show);
        let said = labels(&mut app);
        let own = said.iter().filter(|said| !empty.contains(said));
        assert!(own.count() > 0, "{name}: {said:?}");
        let presses = presses(&mut app);
        let out = [Act::Leave, Act::Close].map(|act| presses.contains(&Press::Lan(act)));
        assert_eq!(out, [true, true], "{name}");
    }
}

/// Where the system lets nobody in yet, no party is offered, and joining is.
#[test]
fn a_party_is_offered_only_where_guests_can_come() {
    let mut app = offline();
    let presses = presses(&mut app);
    let yes = Lan::hosting() == Hosting::Yes;
    assert_eq!(presses.contains(&Press::Lan(Act::Open)), yes);
    assert!(presses.contains(&Press::Lan(Act::Look)));
    assert_eq!(says(&mut app, Phrase::LanNotHere.text(Lang::En)), !yes);
}

#[test]
fn a_party_without_a_name_for_its_host_is_not_opened() {
    let mut app = offline();
    act(&mut app, Act::Open);
    assert!(!crate::lobby::lan::at_a_party(state(&app)));
    assert!(says(&mut app, Phrase::LanNeedsName.text(Lang::En)));
}

/// What was typed outlives the sheet being drawn anew, and goes to the party.
#[test]
fn a_guest_comes_in_with_the_name_and_the_code_typed() {
    let mut app = showing(Page::Answered(samples::answered(Standing::Open)));
    write(&mut app, Entry::Name, "Jonas");
    write(&mut app, Entry::Code, "123 456");
    act(&mut app, Act::ComeIn);
    let code = Code("123 456".into());
    let name = "Jonas".into();
    assert_eq!(asked(&mut app), [Said::ComeIn { name, code }]);
}

/// The room of a party is the lobby's own, with the party's people in it.
#[test]
fn the_hosts_table_is_the_waiting_room() {
    let mut app = host();
    let lobby = &state(&app).lobby;
    assert!(lobby.awaiting().is_some());
    let game = &lobby.games()[0];
    assert!(game.yours);
    let seats: Vec<_> = game
        .seats
        .iter()
        .map(|s| (s.kind, s.taken, s.you))
        .collect();
    let person = |you| (SeatKind::Human, true, you);
    let rest = [
        (SeatKind::Ai, false, false),
        (SeatKind::Human, false, false),
    ];
    assert_eq!(seats, [person(true), person(false), rest[0], rest[1]]);
    assert_eq!(asked(&mut app), [], "the host sits and has a deck");
}

/// The room has no word for its host but Start, so the client gives it.
#[test]
fn the_host_is_ready_as_soon_as_their_deck_is() {
    let mut party = samples::small(1);
    party.tables[0].chairs[0].ready = false;
    let mut app = inside(samples::host(party, samples::door()));
    let said = asked(&mut app);
    assert!(
        matches!(said[..], [Said::Ask(Ask::Ready { ready: true, .. })]),
        "{said:?}"
    );
}

#[test]
fn what_the_room_asks_goes_to_the_party() {
    let mut app = host();
    let game_id = || state_game(&app);
    let id = game_id();
    let seat = |seat, kind, ai: Option<&str>| LobbyRequest::SetSeat {
        game_id: id.clone(),
        seat,
        kind,
        ai: ai.map(Into::into),
        deck_id: None,
        team: None,
    };
    let requests = [
        LobbyRequest::StartGame {
            game_id: id.clone(),
        },
        seat(3, Some(SeatKind::Ai), None),
        seat(2, Some(SeatKind::Human), None),
        LobbyRequest::LeaveGame {
            game_id: id.clone(),
        },
    ];
    let mut said = Vec::new();
    for request in requests {
        let answer = ask(&mut app, request.clone());
        assert!(!matches!(answer, LobbyEvent::Failed(_)), "{request:?}");
        said.extend(asked(&mut app));
    }
    let [
        Said::Order(Order::Start { .. }),
        Said::Order(Order::House {
            chair: 3,
            level,
            deck: Some(_),
            ..
        }),
        Said::Order(Order::Free { chair: 2, .. }),
        Said::Ask(Ask::Stand { .. }),
    ] = said.as_slice()
    else {
        panic!("{said:?}");
    };
    assert_eq!(level, "steady");
}

fn state_game(app: &App) -> String {
    state(app).lobby.games()[0].id.clone()
}

/// A guest sits down with the deck they play, once.
#[test]
fn a_guest_brings_a_deck_once() {
    let mut app = beside_the_table();
    act(&mut app, Act::Sit(1));
    let said = asked(&mut app);
    assert!(matches!(said[..], [Said::Ask(Ask::Sit { .. })]), "{said:?}");
    turn(&mut app, seated());
    let said = asked(&mut app);
    assert!(
        matches!(said[..], [Said::Ask(Ask::Deck { .. })]),
        "{said:?}"
    );
    turn(&mut app, seated());
    assert_eq!(asked(&mut app), []);
    assert!(state(&app).lobby.awaiting().is_some());
}

/// A chair this client never asked for gets no deck from it, nor does one it
/// was refused.
#[test]
fn a_guest_brings_a_deck_only_to_a_chair_they_asked_for() {
    let mut app = guest();
    assert_eq!(asked(&mut app), []);
    assert!(state(&app).lobby.awaiting().is_some());

    let mut app = beside_the_table();
    act(&mut app, Act::Sit(1));
    let mut refused = samples::guest(on_foot());
    refused.refused = Some(Refusal::Changed);
    turn(&mut app, refused);
    turn(&mut app, seated());
    assert_eq!(asked(&mut app), []);
}

/// With no deck chosen the player chooses one in the room.
#[test]
fn a_guest_without_a_chosen_deck_brings_none() {
    let mut app = beside_the_table();
    act(&mut app, Act::Sit(1));
    asked(&mut app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.apply(LobbyEvent::Decks(Vec::new()));
    assert_eq!(state.lobby.selected(), None);
    turn(&mut app, seated());
    assert_eq!(asked(&mut app), []);
}

/// The small party with its guest beside the table.
fn on_foot() -> PartyView {
    let mut party = samples::small(2);
    party.tables[0].chairs[1].sitter = Sitter::Nobody;
    party
}

fn beside_the_table() -> App {
    inside(samples::guest(on_foot()))
}

fn seated() -> Inside {
    samples::guest(samples::small(2))
}

/// The same party goes on to another page.
fn turn(app: &mut App, inside: Inside) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let party = state.offline.as_mut().and_then(|o| o.lan.as_mut());
    let page = Page::Inside(Box::new(inside));
    party.expect("there is a party").turn(page);
    settled(app);
}

/// A party that ends takes its waiting room with it and says why.
#[test]
fn the_end_of_a_party_leaves_its_room() {
    let mut app = guest();
    show(&mut app, Page::Over(Over::Lost));
    assert!(state(&app).lobby.awaiting().is_none());
    assert!(says(&mut app, Phrase::LanLost.text(Lang::En)));
    act(&mut app, Act::Leave);
    assert!(!crate::lobby::lan::at_a_party(state(&app)));
}

/// Another table cannot be made while there is a party, and without one the
/// rooms of this computer are as they were.
#[test]
fn one_plays_at_the_party_or_alone() {
    let mut app = host();
    let create = LobbyRequest::ListGames(GameQuery::default());
    assert!(matches!(ask(&mut app, create), LobbyEvent::Games(games) if games.total == 1));
    act(&mut app, Act::Leave);
    assert!(state(&app).lobby.awaiting().is_none());
    let list = LobbyRequest::ListGames(GameQuery::default());
    assert!(matches!(ask(&mut app, list), LobbyEvent::Games(games) if games.total == 0));
}

/// Over a running game the host can answer for a chair nobody plays, and
/// cannot end the party by the way.
#[test]
fn the_host_lets_the_house_play_from_over_the_table() {
    let mut party = samples::small(1);
    party.tables[0].state = baylee_party_client::room::TableState::Playing;
    party.people[1].here = false;
    let mut app = inside(samples::host(party, samples::door()));
    let on_the_sheet = |app: &mut App, act| presses(app).contains(&Press::Lan(act));
    phase(&mut app, DuelPhase::Playing);
    settled(&mut app);
    assert!(!on_the_sheet(&mut app, Act::Close), "the game is in sight");
    app.world_mut().resource_mut::<LobbyState>().lan.over_table = true;
    settled(&mut app);
    assert!(on_the_sheet(&mut app, Act::LetHousePlay(1, 1)));
    assert!(!on_the_sheet(&mut app, Act::Leave));
    asked(&mut app);
    act(&mut app, Act::LetHousePlay(1, 1));
    let said = asked(&mut app);
    let order = |said: &Said| matches!(said, Said::Order(Order::LetHousePlay { chair: 1, .. }));
    assert!(said.iter().all(order) && said.len() == 1, "{said:?}");
    act(&mut app, Act::Close);
    assert!(!on_the_sheet(&mut app, Act::Close));
}
