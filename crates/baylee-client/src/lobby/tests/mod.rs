//! The lobby's tests: route mapping without a gateway, and node
//! decisions without a window.
//!
//! A test goes with **the screen it is about** — signing in, the table
//! list, the deck builder, printings, settings, the end screen — plus
//! `gateway` for what the client asks of the server and `frame` for the
//! chrome every screen sits in.
//!
//! Every non-test item stays here, because a child module reaches its
//! parent's private items through `use super::*` and a **sibling** reaches
//! nothing at all.

// PLATFORM(browser): a page has no session at Central.
mod account;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod adventure;
mod ai_decks;
mod bans;
mod book_decks;
mod book_games;
mod book_pages;
mod builder;
mod builder_wp4;
mod card_fill;
pub(in crate::lobby) mod carrying;
mod central_door;
mod challenges;
mod commander_once;
mod deck_saves;
mod decks_visit;
mod end_screen;
mod entrance;
mod feed;
mod frame;
pub(in crate::lobby) mod front_keys;
mod front_terms;
mod front_warm;
mod gateway;
mod gateways;
mod guests;
mod header;
mod home;
mod lan;
mod legality;
#[cfg(not(target_arch = "wasm32"))]
mod links;
mod parting;
mod perf;
mod play_lane;
mod printings;
mod ranked;
mod remembrance;
mod report;
mod scenery;
mod settings;
mod shortcuts;
mod shutdown;
mod sign_in;
mod steering;
mod table_settings;
mod tables;
mod transfer;
mod visibility;
mod waiting;
mod way_back;

#[allow(clippy::wildcard_imports)]
use super::*;

#[allow(clippy::wildcard_imports)]
use super::{http::*, press::*, preview::*, scrolling::*, systems::*};

use baylee_client_core::lobby::{
    DeckSummary, GameListing, GameQuery, GameSeat, GameSummary, SeatHandover,
};

use super::decks::DecksPress;
use super::menus::ShellMenu;
use super::play::PlayPress;

/// The book at its decks, as the header's word opens it. It is laid out a
/// frame after it was asked for, and its lines a frame after that.
fn to_decks(app: &mut App) {
    to_chapter(app, Chapter::Decks);
}

/// Gives the client its own window, as every running one has: the book lies in
/// it. A test that needs none has none.
pub(in crate::lobby) fn in_a_window(app: &mut App) {
    let world = app.world_mut();
    let there = world
        .query_filtered::<Entity, With<Window>>()
        .iter(world)
        .next();
    // One the painted home does not cover.
    let window = there.unwrap_or_else(|| {
        let mut window = Window::default();
        window.resolution.set(1000.0, 760.0);
        world.spawn(window).id()
    });
    world.entity_mut(window).insert(bevy::window::PrimaryWindow);
}

/// A gateway that hands over whichever deck is opened, with nothing in it. In
/// a test without one the deck cannot be fetched, and the lobby goes back.
fn hands_out_decks(app: &mut App) {
    app.world_mut().resource_mut::<LobbyState>().server = Some(Box::new(|request| match request {
        LobbyRequest::LoadDeck { deck_id } => LobbyEvent::DeckLoaded {
            name: deck_id.clone(),
            id: deck_id,
            cards: Vec::new(),
            sideboard: Vec::new(),
            commanders: Vec::new(),
            format: String::new(),
        },
        LobbyRequest::Library(baylee_client_core::lobby::library::Request::House) => {
            LobbyEvent::Library(baylee_client_core::lobby::library::Reply::House(Vec::new()))
        }
        _ => LobbyEvent::Games(GameListing::default()),
    }));
}

/// What stands in the open book under this name.
fn book_stop(app: &mut App, id: &str) -> Entity {
    let mut stops = app
        .world_mut()
        .query::<(Entity, &crate::shellkit::focus::Stop)>();
    let mut stops = stops.iter(app.world());
    let found = stops.find(|(_, stop)| stop.table == "book" && stop.id == id);
    found.unwrap_or_else(|| panic!("{id} is not in the book")).0
}

/// Presses it with the keys: the book turns to it, points at it or goes there.
fn press_in_the_book(app: &mut App, id: &str) {
    key_in_the_book(app, id);
    looked_at(app);
}

/// The same, before a frame has passed.
fn key_in_the_book(app: &mut App, id: &str) {
    let entity = book_stop(app, id);
    let stop = app.world().get::<crate::shellkit::focus::Stop>(entity);
    let activated = crate::shellkit::focus::Activated {
        entity,
        stop: *stop.expect("a stop"),
        by_key: true,
    };
    app.world_mut().write_message(activated);
}

/// The book at one of its chapters.
fn to_chapter(app: &mut App, chapter: Chapter) {
    in_a_window(app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .read_book(chapter);
    looked_at(app);
}

/// More than a second of frames: a page has turned by then, and the book, which
/// reads its facts anew some times a second, has them as they are.
pub(in crate::lobby) fn looked_at(app: &mut App) {
    use bevy::time::TimeUpdateStrategy;
    let was = app.world_mut().remove_resource::<TimeUpdateStrategy>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(100),
    ));
    for _ in 0..12 {
        app.update();
    }
    app.insert_resource(was.unwrap_or(TimeUpdateStrategy::Automatic));
}

/// Opens the Create-table sheet and opens the table it describes, as a
/// player's two presses do (WP2).
fn open_a_table(app: &mut App) {
    press(app, Press::Play(PlayPress::CreateTable));
    tap_control(app, "open table", |p| *p == Press::Play(PlayPress::Open));
}

fn body(request: &ehttp::Request) -> serde_json::Value {
    serde_json::from_slice(&request.body).expect("a JSON body")
}

fn answer(status: u16, body: &str) -> ehttp::Response {
    ehttp::Response {
        url: "http://gw/".to_string(),
        ok: (200..300).contains(&status),
        status,
        status_text: String::new(),
        headers: ehttp::Headers::new(&[]),
        bytes: body.as_bytes().to_vec(),
    }
}

/// A headless app wired exactly as the plugin wires a real one. No
/// renderer, so this exercises the systems and the node tree, not pixels.
pub(in crate::lobby) fn headless() -> App {
    let mut app = before_first_frame();
    app.update();
    settle(&mut app);
    app
}

fn before_first_frame() -> App {
    let mut app = App::new();
    // Node carries InheritedVisibility; propagate it just as the real client
    // does so keyboard tests exercise visible controls instead of hidden defaults.
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin);
    app.add_plugins(MinimalPlugins)
        .add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<DuelPhase>()
        .add_message::<DuelCommand>()
        .add_message::<KeyboardInput>()
        .add_message::<PointerClick>()
        .add_message::<PointerScroll>()
        .add_message::<PointerDrag>()
        .add_message::<PointerDragEnd>()
        .add_message::<bevy::picking::events::PointerDragDrop>()
        // The duel plugin's startup system would load these; a test has
        // no asset server and does not need one to build a tree.
        .insert_resource(UiFonts {
            text: Handle::default(),
            medium: Handle::default(),
            bold: Handle::default(),
            italic: Handle::default(),
            medium_italic: Handle::default(),
            serif: Handle::default(),
            serif_italic: Handle::default(),
            icons: Handle::default(),
            mana: Handle::default(),
            signs: Handle::default(),
        })
        // `MinimalPlugins` brings no `InputPlugin`, and `leave_keys` reads the
        // key state the way every other handler does. The resource alone and
        // not the plugin: the plugin clears `just_pressed` in `PreUpdate`, so
        // a key pressed by a test would be gone before `Update` ran.
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(LobbyPlugin);
    // The startup probe asks a gateway whether sign-ups are open. Left
    // pointing at the default address it reaches a gateway that happens to
    // be running on this machine, and that answer lands a frame or two
    // later — inside whatever the test is measuring. An address no request
    // can be built from keeps a headless test off the network entirely.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        // This fixture exercises the reusable gateway/browser UI. Native
        // account-first behavior has its own Central tests and real UI fixture.
        *state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateway.clear();
        state.gateway_selected = true;
        state.lobby.set_gateway_ready(true);
        state.lobby.set_registration(Registration::Open);
        // The live gateway is in every list, and its `/info` answer would
        // land the same way: marked as asked, it is never asked.
        state.probes.insert(
            baylee_client_core::lobby::gateway_list::PINNED.to_string(),
            Probe::Asking,
        );
    }
    app
}

/// Turns the front door back to the gateway form, landed: where a launch
/// starts, and where "Play offline" and the saved gateways are.
fn to_gateway_face(app: &mut App) {
    app.world_mut().resource_mut::<LobbyState>().leave_gateway();
    settle(app);
}

/// Lands the front door on the panel the lobby asks for, as if its motion
/// had run its course, and draws that panel.
pub(in crate::lobby) fn settle(app: &mut App) {
    app.world_mut()
        .resource_scope(|world, mut motion: Mut<super::front::FrontMotion>| {
            motion.settle(world.resource::<LobbyState>());
        });
    app.update();
}

/// Lets the page in front come up, so that it is drawn from what the lobby
/// knows by then.
pub(in crate::lobby) fn stand(app: &mut App) {
    let began = std::time::Instant::now();
    loop {
        let world = app.world();
        let lies = world
            .get_resource::<super::shell::parting::Parting>()
            .is_some_and(super::shell::parting::Parting::lies);
        let over = world
            .get_resource::<super::home::Heat>()
            .is_some_and(|heat| heat.over_the_page().is_some());
        app.update();
        if !lies && !over {
            return;
        }
        assert!(began.elapsed().as_secs() < 20, "the page never stands");
    }
}

/// The presses a player can make: every control drawn, less the kit's
/// disabled ones (drawn and focusable for their reason, answering nothing).
pub(in crate::lobby) fn presses(app: &mut App) -> Vec<Press> {
    let mut query = app
        .world_mut()
        .query_filtered::<&Press, Without<crate::shellkit::controls::Disabled>>();
    let mut found: Vec<Press> = query.iter(app.world()).copied().collect();
    found.sort_by_key(|p| format!("{p:?}"));
    found
}

fn roots(app: &mut App) -> Vec<Entity> {
    let mut query = app.world_mut().query_filtered::<Entity, With<LobbyRoot>>();
    query.iter(app.world()).collect()
}

fn typed(ch: char) -> KeyboardInput {
    KeyboardInput {
        key_code: KeyCode::KeyA,
        logical_key: Key::Character(ch.to_string().into()),
        state: bevy::input::ButtonState::Pressed,
        text: Some(ch.to_string().into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}

/// A named key with no text of its own, for the ones a text field answers.
fn pressed(key_code: KeyCode, logical_key: Key) -> KeyboardInput {
    KeyboardInput {
        key_code,
        logical_key,
        state: bevy::input::ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}

/// Finds the control carrying a press this predicate accepts, and taps it.
///
/// By what the press *is*, not by which entity holds it: a room's buttons
/// carry the row they belong to and the chair they point at, and a test that
/// went looking for an entity would be asserting about the tree rather than
/// about the control.
fn tap_control(app: &mut App, what: &str, pick: impl Fn(&Press) -> bool) {
    let entity = {
        let mut query = app.world_mut().query::<(Entity, &Press)>();
        let found: Vec<(Entity, Press)> = query
            .iter(app.world())
            .map(|(e, p)| (e, *p))
            .filter(|(_, p)| pick(p))
            .collect();
        assert_eq!(found.len(), 1, "controls that are {what}: {found:?}");
        found[0].0
    };
    tap(app, entity);
    // The mailbox is drained one frame at a time and an answer chains into
    // the next request, so one press settles over several frames.
    for _ in 0..6 {
        app.update();
    }
}

/// Every text drawn: each `Text`, each `TextSpan`, the reconstructed plain
/// sentence of any multi-span `Text` paragraph, and the reconstructed plain
/// sentence of any [`super::front::links::LinkedSentence`] row (omitting
/// private-use icon glyphs).
fn labels(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<(&Text, Option<&Children>)>();
    let mut said: Vec<String> = Vec::new();
    let mut multi: Vec<(String, Vec<Entity>)> = Vec::new();
    for (t, kids) in query.iter(app.world()) {
        said.push(t.0.clone());
        if let Some(kids) = kids {
            multi.push((t.0.clone(), kids.to_vec()));
        }
    }
    let mut spans = app.world_mut().query::<&TextSpan>();
    said.extend(spans.iter(app.world()).map(|t| t.0.clone()));
    for (head, kids) in multi {
        let mut full = head;
        for kid in kids {
            if let Some(span) = app.world().get::<TextSpan>(kid) {
                let is_icon = span
                    .0
                    .chars()
                    .any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
                if !is_icon {
                    full.push_str(&span.0);
                }
            }
        }
        if !said.contains(&full) {
            said.push(full);
        }
    }
    let linked_rows: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<super::front::links::LinkedSentence>>()
        .iter(app.world())
        .collect();
    for row in linked_rows {
        let mut sentence = String::new();
        collect_linked_sentence_text(app.world(), row, &mut sentence);
        if !sentence.is_empty() && !said.contains(&sentence) {
            said.push(sentence);
        }
    }
    said
}

fn collect_linked_sentence_text(world: &World, entity: Entity, out: &mut String) {
    use super::front::links::{HyperlinkPart, SpanRole};
    let skip_icon = world
        .get::<HyperlinkPart>(entity)
        .is_some_and(|part| part.role == SpanRole::Icon);
    if !skip_icon && let Some(text) = world.get::<Text>(entity) {
        out.push_str(&text.0);
    }
    if let Some(kids) = world.get::<Children>(entity) {
        for kid in kids.iter() {
            collect_linked_sentence_text(world, kid, out);
        }
    }
}

/// Moves the app into a phase and lets that transition's systems run.
pub(in crate::lobby) fn phase(app: &mut App, next: DuelPhase) {
    app.world_mut()
        .resource_mut::<NextState<DuelPhase>>()
        .set(next);
    app.update();
}

/// A window of a given width, so the breakpoints can be exercised without
/// a windowing system.
pub(in crate::lobby) fn sized(app: &mut App, width: f32) {
    let mut existing = app.world_mut().query::<&mut Window>();
    if let Some(mut window) = existing.iter_mut(app.world_mut()).next() {
        window.resolution.set(width, 900.0);
        return;
    }
    let mut window = Window::default();
    window.resolution.set(width, 900.0);
    app.world_mut().spawn(window);
}

/// Two cards, in the shape `GET /pool` sends them.
pub(in crate::lobby) fn pool_cards() -> Vec<baylee_client_core::PoolCard> {
    serde_json::from_value(serde_json::json!([
        {
            "index": 1,
            "name": "Llanowar Elves",
            "english_name": "Llanowar Elves",
            "mana_cost": "{G}",
            "cmc": 1,
            "colors": "G",
            "identity": "G",
            "type_line": "Creature — Elf Druid",
            "kinds": ["Creature"],
            "stats": "1/1",
            "oracle_text": "{T}: Add {G}.",
            "coverage": "implemented",
            "note": null,
            "commander": false,
            "basic_land": false
        },
        {
            "index": 2,
            "name": "Forest",
            "english_name": "Forest",
            "mana_cost": "",
            "cmc": 0,
            "colors": "",
            "identity": "G",
            "type_line": "Basic Land — Forest",
            "kinds": ["Land"],
            "stats": null,
            "oracle_text": "",
            "coverage": "implemented",
            "note": null,
            "commander": false,
            "basic_land": true
        }
    ]))
    .expect("the pool shape")
}

/// A lobby signed in, with a deck listed and the pool loaded.
pub(in crate::lobby) fn stocked(app: &mut App) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "tok".to_string(),
        username: None,
    });
    state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
        id: "d1".to_string(),
        name: "Allytifact".to_string(),
        cards: 96,
        sideboard: 0,
        commanders: Vec::new(),
        ..Default::default()
    }]));
    state.lobby.apply(LobbyEvent::Pool {
        cards: pool_cards(),
        has_text: true,
        keeps_waiting: true,
    });
}

/// Signs out the way a player does: the account pill, then Sign out in
/// its menu (the shell design, §2.1).
fn sign_out_from_the_header(app: &mut App) {
    use super::header::HeaderPress;
    // Offline there is no account: the gateway pill's menu leaves.
    let offline = app.world().resource::<LobbyState>().lobby.offline();
    let pill = if offline {
        HeaderPress::Gateway
    } else {
        HeaderPress::Account
    };
    tap_control(app, "the pill", |p| *p == Press::Header(pill));
    tap_control(app, "sign out", |p| {
        *p == Press::Header(HeaderPress::SignOut)
    });
}

/// Presses one control by name, in one line.
pub(in crate::lobby) fn press(app: &mut App, wanted: Press) {
    let target = press_target(app, wanted);
    tap(app, target);
    app.update();
}

/// The entity carrying a control, so a test can press it.
fn press_target(app: &mut App, wanted: Press) -> Entity {
    let mut query = app.world_mut().query::<(Entity, &Press)>();
    let found = query.iter(app.world()).find(|(_, press)| **press == wanted);
    match found {
        Some((entity, _)) => entity,
        None => panic!("{wanted:?} is not on screen: {:?}", presses(app)),
    }
}

/// A plain press on one control.
fn tap(app: &mut App, entity: Entity) {
    app.world_mut()
        .resource_mut::<Messages<PointerClick>>()
        .write(aimed(
            entity,
            crate::test_pointer::Click {
                button: PointerButton::Primary,
                hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                duration: std::time::Duration::ZERO,
                count: 1,
            },
        ));
}

/// A pointer event aimed at one entity. The location is required and
/// never read by anything the lobby runs.
pub(in crate::lobby) fn aimed<E: crate::test_pointer::Aim>(entity: Entity, event: E) -> E::Event {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::pointer::{Location, PointerId};
    use bevy::window::WindowRef;
    crate::test_pointer::aim(
        PointerId::Mouse,
        Location {
            target: NormalizedRenderTarget::Window(
                WindowRef::Primary
                    .normalize(Some(Entity::PLACEHOLDER))
                    .expect("a window reference"),
            ),
            position: Vec2::ZERO,
        },
        event,
        entity,
    )
}

/// What a field's box holds, in order: each run of text as itself, and the
/// caret as a bar.
///
/// Reading the *children* rather than a string is the whole point — the caret
/// is a node between two runs now, and where it sits in that row is where it
/// is drawn on screen.
fn drawn_field(app: &mut App, field: Field) -> Vec<String> {
    let mut boxes = app.world_mut().query::<(&Press, &Children)>();
    let box_kids: Vec<Entity> = boxes
        .iter(app.world())
        .find(|(press, _)| **press == Press::Shared(SharedPress::Focus(field)))
        .map_or_default(|(_, children)| children.iter().collect());
    // Runs live inside the box's `FieldTrack` viewport.
    let kids: Vec<Entity> = box_kids
        .iter()
        .copied()
        .find(|&kid| app.world().get::<super::field::FieldTrack>(kid).is_some())
        .and_then(|track| {
            app.world()
                .get::<Children>(track)
                .map(|children| children.iter().collect())
        })
        .unwrap_or(box_kids);
    kids.into_iter()
        .filter_map(|kid| {
            if app.world().get::<Caret>(kid).is_some() {
                Some("|".to_string())
            } else {
                // The spacer and the eye at the end of a password box carry
                // neither a `Text` nor a `Caret`, and are not what this reads.
                app.world().get::<Text>(kid).map(|text| text.0.clone())
            }
        })
        .collect()
}

/// How many runs on screen carry the selection fill.
fn fills(app: &mut App) -> usize {
    let mut query = app.world_mut().query::<&BackgroundColor>();
    query
        .iter(app.world())
        .filter(|fill| fill.0 == crate::shellkit::tokens::SELECTION)
        .count()
}

/// What the leaves of one chapter say, from the first to the last, with what
/// is folded away on a phone laid open.
fn read_through(app: &mut App, chapter: Chapter) -> std::collections::BTreeSet<String> {
    let mut all = std::collections::BTreeSet::new();
    all.extend(labels(app));
    for _ in 0..40 {
        front_keys::press_key(app, KeyCode::PageDown, Key::PageDown, &[]);
        looked_at(app);
        if !app.world().resource::<LobbyState>().reads(chapter) {
            break;
        }
        all.extend(labels(app));
    }
    all
}

/// The words two languages' pages have in common: a word only counts with four
/// letters of the alphabet in a row, so numbers, signs and marks do not.
/// `names` are what players and cards are called, and what both languages say
/// alike.
fn said_alike(
    one: &std::collections::BTreeSet<String>,
    other: &std::collections::BTreeSet<String>,
    names: &[&str],
) -> Vec<String> {
    let words = |line: &str| {
        let mut rest = line.to_owned();
        for name in names {
            rest = rest.replace(name, " ");
        }
        rest.split(|c: char| !c.is_alphabetic())
            .any(|word| word.chars().count() >= 4)
    };
    one.intersection(other)
        .filter(|line| words(line))
        .cloned()
        .collect()
}
