//! The LAN party's sheet and its waiting room, over the party's ready-made
//! pages (`baylee_party_client::samples`): no socket is opened.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::lobby::lan::party::Party;
use crate::lobby::lan::{Act, Entry};
use crate::lobby::offline::Offline;
use crate::shellkit::focus::ShellField;
use crate::shellkit::{ShellMetrics, TextSize, Viewport, controls::Kit};
use baylee_client_core::lobby::{LobbyRequest, SeatKind};
use baylee_client_core::settings_map::{Builds, Section};
use baylee_party_client::host::Order;
use baylee_party_client::room::{Ask, PartyView, Refusal, Sitter};
use baylee_party_client::{
    Code, Door, Firewall, Hosting, InTheWay, Inside, Lan, Over, Page, Permission, Permitted,
    Press as Said, Question, Standing, Way, samples,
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

fn step(rule: InTheWay, question: Question) -> Page {
    Page::Firewall(Firewall { rule, question })
}

/// What the host reads before the press and what they can do, for every state of the
/// step before a party on Windows.
#[test]
fn the_host_reads_what_windows_will_ask_before_the_press() {
    use InTheWay::{Barred, Blocked, Missing, NotPrivate, Shut, Unknown};
    use Question::{Asking, No, NotYet};
    let ask = [Act::Allow, Act::Leave];
    let look = [Act::Again, Act::Leave];
    let cases = [
        (
            Missing,
            NotYet,
            vec![
                Phrase::LanLetThrough,
                Phrase::LanAsksOnce,
                Phrase::LanOpensPort,
            ],
            &ask[..],
        ),
        (Missing, Asking, vec![Phrase::LanAsking], &[Act::Leave][..]),
        (Missing, No, vec![Phrase::LanSaidNo], &ask),
        (
            Blocked,
            NotYet,
            vec![
                Phrase::LanShutOut,
                Phrase::LanAsksMore,
                Phrase::LanOpensPort,
            ],
            &ask,
        ),
        (Barred, NotYet, vec![Phrase::LanBarred], &look),
        (Shut, NotYet, vec![Phrase::LanShut], &look),
        (NotPrivate, NotYet, vec![Phrase::LanNotPrivate], &look),
        (Unknown, NotYet, vec![Phrase::LanUnsaid], &look),
    ];
    let mut app = offline();
    for (rule, question, said, can) in cases {
        show(&mut app, step(rule, question));
        for phrase in said {
            assert!(
                says(&mut app, phrase.text(Lang::En)),
                "{rule:?}: {phrase:?}"
            );
        }
        let there = presses(&mut app);
        for act in [Act::Allow, Act::Again, Act::Leave] {
            let there = there.contains(&Press::Lan(act));
            assert_eq!(there, can.contains(&act), "{rule:?} {question:?}: {act:?}");
        }
    }
}

/// Nothing is asked of Windows but by this press.
#[test]
fn only_allow_lets_windows_ask() {
    let mut app = showing(step(InTheWay::Missing, Question::NotYet));
    assert_eq!(asked(&mut app), []);
    act(&mut app, Act::Allow);
    assert_eq!(asked(&mut app), [Said::Allow]);
}

/// A sentence that quotes a button, a section or Windows says what stands there.
#[test]
fn the_step_quotes_what_is_there_in_every_language() {
    for lang in Lang::ALL {
        for asks in [Phrase::LanAsksOnce, Phrase::LanAsksMore] {
            let said = asks.text(lang);
            for quoted in [Phrase::LanAllow.text(lang), "Microsoft Windows"] {
                assert!(said.contains(quoted), "{lang:?}: {quoted} in {said}");
            }
        }
        let opens = Phrase::LanOpensPort.text(lang);
        assert!(
            opens.contains(Phrase::SectionNetwork.text(lang)),
            "{lang:?}"
        );
        assert!(opens.contains("28799"), "{lang:?}");
    }
}

/// While the party is open, what keeps guests out comes first and takes the code's place.
/// The door is locked with it, so it is said once and there is no button to open it.
#[test]
fn a_host_reads_why_nobody_comes_in_any_more() {
    let walls = [
        (InTheWay::Missing, Phrase::LanWall),
        (InTheWay::Blocked, Phrase::LanWall),
        (InTheWay::NotPrivate, Phrase::LanNotPrivate),
        (InTheWay::Unknown, Phrase::LanUnsaid),
    ];
    let buttons = [Act::Lock(true), Act::Lock(false), Act::NewCode].map(Press::Lan);
    for (wall, why) in walls {
        let door = Door {
            wall: Some(wall),
            way: Way::Locked,
            ..samples::door()
        };
        let mut app = inside(samples::host(samples::small(1), door));
        let said = labels(&mut app);
        let times = |words| said.iter().filter(|said| said.as_str() == words).count();
        assert_eq!(times(Phrase::LanLockedHere.text(Lang::En)), 1, "{wall:?}");
        assert_eq!(times(why.text(Lang::En)), 1, "{wall:?}");
        assert!(!says(&mut app, Phrase::LanReadOut.text(Lang::En)));
        let there = presses(&mut app);
        assert!(!buttons.iter().any(|one| there.contains(one)), "{wall:?}");
    }
    let mut app = host();
    let there = presses(&mut app);
    assert!(there.contains(&buttons[0]) && there.contains(&buttons[2]));
}

/// The step stands whole in a small window and in a large one, in every language: its
/// buttons in sight and nothing to scroll for.
#[test]
fn the_step_fits_a_small_and_a_large_window() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    for (width, height) in [(1024.0, 640.0), (2560.0, 1440.0)] {
        let (mut app, fonts) = layout_app();
        app.insert_resource(fonts);
        app.init_resource::<LobbyState>();
        let mut window = Window::default();
        window.resolution.set(width, height);
        app.world_mut().spawn(window);
        crate::lobby::lan::install_sheet(&mut app);
        let steps = samples::every().into_iter();
        let steps = steps.filter(|(_, page)| matches!(page, Page::Firewall(_)));
        let steps: Vec<_> = steps.collect();
        assert!(steps.len() >= 8, "every state of the step");
        let mut spoken = None;
        for (lang, (name, page)) in Lang::ALL
            .into_iter()
            .flat_map(|lang| steps.iter().map(move |step| (lang, step.clone())))
        {
            if spoken != Some(lang) {
                crate::face::testing::speak(&mut app, lang);
                spoken = Some(lang);
            }
            let told = format!("{lang:?}, {name}, {width}x{height}");
            let mut state = LobbyState::default();
            state.lobby.set_lang(lang);
            let mut offline = Offline::without_a_file();
            offline.lan = Some(Party::new(Lan::shown(page), 2));
            state.offline = Some(offline);
            crate::lobby::lan::press(Act::Show, &mut state, &Mailbox::default());
            app.insert_resource(state);
            app.update();
            // Nothing here has a camera, which would give the sheet its window's size.
            let world = app.world_mut();
            let mut roots = world.query_filtered::<&mut Node, Without<ChildOf>>();
            for mut root in roots.iter_mut(world) {
                (root.width, root.height) = (Val::Px(width), Val::Px(height));
            }
            for _ in 0..3 {
                app.update();
            }
            let world = app.world_mut();
            let mut lists = world.query::<(&Node, &ComputedNode)>();
            let lists: Vec<f32> = lists
                .iter(world)
                .filter(|(list, _)| list.overflow.y == OverflowAxis::Scroll)
                .map(|(_, laid)| laid.content_size.y - laid.size.y)
                .collect();
            assert!(!lists.is_empty(), "{told}: a sheet scrolls where it must");
            assert!(
                lists.iter().all(|hidden| *hidden <= 0.5),
                "{told}: {lists:?}"
            );
            let mut buttons = world.query::<(Entity, &Press)>();
            let buttons: Vec<Entity> = buttons
                .iter(world)
                .filter(|(_, press)| {
                    matches!(press, Press::Lan(Act::Allow | Act::Again | Act::Leave))
                })
                .map(|(button, _)| button)
                .collect();
            assert!(!buttons.is_empty(), "{told}");
            for button in buttons {
                let at = bounds(world, button);
                let inside =
                    at.min.x >= 0.0 && at.min.y >= 0.0 && at.max.x <= width && at.max.y <= height;
                assert!(inside, "{told}: {at:?}");
            }
        }
    }
}

/// The settings' network page as a Windows build draws it: the presses on it and its words.
fn network_page(stands: Option<Permitted>, builds: Builds) -> (Vec<Press>, Vec<String>) {
    use crate::shellkit::header::testing::layout_app;
    let (mut app, fonts) = layout_app();
    let mut state = LobbyState::default();
    if let Some(stands) = stands {
        state.lan.stands(Permission::shown(stands));
    }
    crate::settingsui::show(&mut state, Section::Network);
    let settings = crate::settings::ClientSettings::default();
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(Viewport::desktop(1920.0, 1080.0), TextSize::M),
        language: Lang::En,
    };
    let mut commands = app.world_mut().commands();
    let root = commands.spawn(Node::default()).id();
    let view = crate::settingsui::View {
        state: &state,
        prefs: &baylee_client_core::prefs::Preferences::default(),
        settings: Some(&settings),
        graphics: crate::settingsui::keys::shown_graphics(Some(&settings), None),
        two_samples: true,
        trial: None,
        builds,
        metrics: Metrics::of(1920.0),
        stands_still: None,
        scroll: 0.0,
        sheet_scroll: 0.0,
        nav_scroll: 0.0,
    };
    crate::settingsui::screen(&mut commands, root, &view, kit);
    app.world_mut().flush();
    (presses(&mut app), labels(&mut app))
}

/// The switch is there only where Windows asks. It is one while others may join, and
/// says how it stands otherwise: only opening a party turns it on.
#[test]
fn the_settings_take_back_what_windows_was_asked() {
    let take = Press::Settings(SettingsPress::NoLanGuests);
    let row = Phrase::RowLanGuests.text(Lang::En);
    let has = |said: &[String], words: &str| said.iter().any(|said| said.contains(words));
    let (pressed, said) = network_page(Some(Permitted::Yes), Builds::WINDOWS);
    assert!(pressed.contains(&take) && has(&said, row));
    assert!(has(&said, Phrase::HelpLanGuests.text(Lang::En)));
    for (stands, words) in [
        (Permitted::No, Phrase::CardFillStatusOff.text(Lang::En)),
        (Permitted::Asking, Phrase::LanAsking.text(Lang::En)),
        (Permitted::Looking, "…"),
    ] {
        let (pressed, said) = network_page(Some(stands), Builds::WINDOWS);
        assert!(!pressed.contains(&take), "{stands:?}");
        assert!(has(&said, row) && has(&said, words), "{stands:?}");
    }
    let (pressed, said) = network_page(None, Builds::DESKTOP);
    assert!(!pressed.contains(&take) && !has(&said, row));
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
