//! The choice of the gateway: the order of the cards, what each state says,
//! the panel for an address, a card's menu, and all of it by keys and by a
//! finger. Every way by a controller is walked in [`super::steering`].

#[allow(clippy::wildcard_imports)]
use super::*;

use super::super::gateway::GatewayPress;
use super::super::menus::ShellMenu;
use super::front_keys::{clears_a_despawned_focus, focused, press_key, tab};
use crate::shellkit::InputClass;
use baylee_client_core::lobby::gateway_info::GatewayInfo;
use baylee_client_core::lobby::gateway_list::PINNED;

const A: &str = "https://a.example";
const B: &str = "https://b.example";
const C: &str = "https://c.example";

/// A gateway that fits this client, with this many players.
fn open(name: &str, players: u32) -> Probe {
    Probe::Known(GatewayInfo {
        name: Some(name.to_string()),
        version: "0.1.0".to_string(),
        protocol_version: baylee_protocol::PROTOCOL_VERSION,
        view_version: baylee_view::VIEW_VERSION,
        players_online: Some(players),
        games_running: Some(1),
        rooms_waiting: Some(2),
        ..GatewayInfo::default()
    })
}

fn of_view(view: u32) -> Probe {
    let Probe::Known(info) = open("Hall", 1) else {
        unreachable!()
    };
    Probe::Known(GatewayInfo {
        view_version: view,
        ..info
    })
}

/// The choice with these gateways, each having said this.
fn chooses(app: &mut App, gateways: &[(&str, Probe)]) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.gateways = gateways.iter().map(|(url, _)| (*url).to_owned()).collect();
    for (url, probe) in gateways {
        state.probes.insert((*url).to_owned(), probe.clone());
    }
    to_gateway_face(app);
    // The cards come in one after the other, by the clock, and the ring goes
    // on none that is not there yet. A machine that draws these frames in a
    // few milliseconds pressed its keys before the fourth card stood.
    looked_at(app);
}

/// The choice with so many gateways, as [`super::steering`] walks it.
pub(super) fn choosing(app: &mut App, many: usize) {
    let urls: Vec<String> = (0..many).map(|n| format!("https://{n}.example")).collect();
    let gateways: Vec<(&str, Probe)> = urls
        .iter()
        .map(|url| (url.as_str(), open("Hall", 3)))
        .collect();
    chooses(app, &gateways);
}

/// The addresses of the cards, in the order they stand.
fn cards(app: &App) -> Vec<String> {
    let state = app.world().resource::<LobbyState>();
    state
        .gateway_cards()
        .into_iter()
        .map(|at| state.displayed_gateways()[at].clone())
        .collect()
}

fn of_card(press: GatewayPress, at: usize) -> Press {
    Press::Front(FrontPress::OfGateway(press, at))
}

/// Opens the menu of the card of the gateway `at` and presses this in it.
pub(super) fn by_menu(app: &mut App, item: GatewayPress, at: usize) {
    press(
        app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Gateway(at))),
    );
    app.update();
    press(app, of_card(item, at));
}

/// The front door in a window of this shape, at the scale the client draws a
/// phone's canvas at.
fn door(shape: super::steering::Shape) -> App {
    use baylee_client_kit::scale::{is_phone, shell_scale};
    let mut app = super::steering::front_door(shape);
    let window = Vec2::new(shape.0, shape.1);
    if is_phone(window, shape.2) {
        app.insert_resource(UiScale(shell_scale(
            window,
            window,
            crate::shellkit::Platform::Mobile,
            shape.2,
        )));
    }
    app
}

#[test]
fn the_cards_stand_where_the_player_looks_for_them() {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    app.world_mut().resource_mut::<LobbyState>().uses.record(B);
    chooses(
        &mut app,
        &[
            ("https://down.example", Probe::Silent),
            (
                "https://new.example",
                of_view(baylee_view::VIEW_VERSION + 1),
            ),
            ("https://few.example", open("Few", 2)),
            ("https://many.example", open("Many", 20)),
            (PINNED, open("Sanctuary", 1)),
            (B, open("Last", 0)),
        ],
    );
    let want = [
        B,
        PINNED,
        "https://many.example",
        "https://few.example",
        "https://new.example",
        "https://down.example",
    ];
    assert_eq!(cards(&app), want);

    // What the player puts first stands first, before the one used last.
    let few = 2;
    by_menu(&mut app, GatewayPress::Default(true), few);
    assert_eq!(cards(&app)[..2], ["https://few.example", B]);
    let kept = |app: &App| {
        app.world()
            .resource::<crate::settings::ClientSettings>()
            .default_gateway
            .clone()
    };
    assert_eq!(kept(&app).as_deref(), Some("https://few.example"));
    by_menu(&mut app, GatewayPress::Default(false), few);
    assert_eq!(cards(&app), want);
    assert_eq!(kept(&app), None);
}

/// A card must not move away under a press: while one is pointed at, stands
/// under the ring or has its menu open, an answer changes what it says and
/// not where it stands.
#[test]
fn an_answer_moves_no_card_from_under_a_menu() {
    let mut app = headless();
    chooses(&mut app, &[(A, open("A", 5)), (B, Probe::Asking)]);
    assert_eq!(cards(&app), [A, B]);
    let answers = |app: &mut App, players| {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .probes
            .insert(B.into(), open("B", players));
        app.update();
        app.update();
    };
    app.world_mut().resource_mut::<LobbyState>().menu = Some(ShellMenu::Gateway(0));
    app.update();
    answers(&mut app, 50);
    assert_eq!(cards(&app), [A, B], "held while the menu is open");
    app.world_mut().resource_mut::<LobbyState>().menu = None;
    app.update();
    app.update();
    assert_eq!(cards(&app), [B, A], "and in order once it is shut");
}

#[test]
fn every_state_of_a_gateway_is_said_with_what_to_do() {
    let mut app = headless();
    let theirs = baylee_view::VIEW_VERSION;
    let states = [
        (open("Hall", 1), None),
        (Probe::Asking, Some(Phrase::GatewayCheckingShort)),
        (Probe::Silent, Some(Phrase::GatewayDown)),
        (of_view(theirs - 1), Some(Phrase::GatewayTooOld)),
        (of_view(theirs + 1), Some(Phrase::GatewayTooNew)),
        (Probe::Older, Some(Phrase::GatewayVeryOld)),
    ];
    let all: Vec<&str> = states
        .iter()
        .filter_map(|(_, said)| said.map(|said| said.text(Lang::En)))
        .collect();
    for (probe, said) in &states {
        chooses(&mut app, &[(A, probe.clone())]);
        let drawn = labels(&mut app);
        let found: Vec<&&str> = all
            .iter()
            .filter(|sentence| {
                drawn
                    .iter()
                    .any(|label| label.lines().next() == Some(sentence))
            })
            .collect();
        let want = said.map(|said| said.text(Lang::En));
        assert_eq!(found, want.iter().collect::<Vec<_>>(), "{probe:?}");
        let todo = match said {
            Some(Phrase::GatewayTooNew) => {
                Some(baylee_client_core::updating::Updating::default().short())
            }
            Some(Phrase::GatewayTooOld | Phrase::GatewayVeryOld) => {
                Some(Phrase::GatewayOperatorUpdates)
            }
            _ => None,
        };
        if let Some(todo) = todo {
            let todo = todo.text(Lang::En);
            assert!(
                drawn.iter().any(|label| label.lines().nth(1) == Some(todo)),
                "{probe:?}: what to do is said: {drawn:?}"
            );
        }
        // The numbers stand there only when nothing has to be said.
        let numbers = drawn.iter().filter(|label| *label == "2").count();
        assert_eq!(numbers == 1, said.is_none(), "{probe:?}: {drawn:?}");
        assert!(
            presses(&mut app).contains(&Press::Front(FrontPress::SelectGateway(0))),
            "{probe:?}: and none of it is a refusal"
        );
    }
}

/// The field is open where nothing is saved, its button grey until something
/// is typed, and an empty field is no mistake.
#[test]
fn an_empty_field_is_no_mistake() {
    let mut app = headless();
    let field = |app: &mut App, text: &str| {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .bypass_change_detection()
            .lobby
            .set_field(Field::Gateway, text);
        app.update();
        app.update();
    };
    let adds = Press::Front(FrontPress::AddGateway);
    chooses(&mut app, &[]);
    field(&mut app, "");
    assert!(!presses(&mut app).contains(&adds), "grey while empty");
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .focus_on(Field::Gateway);
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    let state = app.world().resource::<LobbyState>();
    assert_ne!(state.lobby.tone(), Tone::Refusal, "and Enter says nothing");
    assert_eq!(state.adding, None);
    field(&mut app, "https://new.example");
    assert!(presses(&mut app).contains(&adds), "typed, it answers");

    // With one saved the field is behind its card.
    chooses(&mut app, &[(A, open("A", 1))]);
    assert!(!presses(&mut app).contains(&adds));
    press(&mut app, Press::Front(FrontPress::AddPanel(true)));
    assert!(presses(&mut app).contains(&adds));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.focus(), Field::Gateway);
    assert!(state.lobby.typing_here(), "the caret waits in it");
    press(&mut app, Press::Front(FrontPress::AddPanel(false)));
    app.update();
    assert_eq!(
        focused(&app).map(|stop| stop.id),
        Some("add-gateway"),
        "the ring goes back to what opened it"
    );
    assert!(!presses(&mut app).contains(&adds));
    assert!(!app.world().resource::<LobbyState>().lobby.typing_here());
}

/// The search comes with the sixth gateway, and says so when it finds none.
#[test]
fn the_search_is_there_for_a_long_list_only() {
    let mut app = headless();
    let searched = Press::Shared(SharedPress::Focus(Field::GatewaySearch));
    choosing(&mut app, 5);
    assert!(!presses(&mut app).contains(&searched));
    choosing(&mut app, 6);
    assert!(presses(&mut app).contains(&searched));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::GatewaySearch, "nowhere");
    app.update();
    assert!(cards(&app).is_empty());
    let none = Phrase::GatewayNoMatches.text(Lang::En);
    assert!(labels(&mut app).iter().any(|label| label == none));
}

#[test]
fn a_redrawn_gateway_does_not_choose_its_neighbour() {
    use crate::ui_button::testing;
    use bevy::picking::pointer::{PointerAction, PointerId};
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    testing::install(&mut app);
    chooses(&mut app, &[(A, open("A", 1)), (B, open("B", 1))]);
    let select = Press::Front(FrontPress::SelectGateway(0));
    let before = press_target(&mut app, select);
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(before),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .gateways
        .swap(0, 1);
    app.update();
    let after = press_target(&mut app, select);
    assert_ne!(before, after);
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(after),
        &[PointerAction::Release(PointerButton::Primary)],
    );
    assert!(!app.world().resource::<LobbyState>().gateway_selected);
}

#[test]
fn a_gateway_leaves_the_list_only_once_the_player_says_so() {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    app.world_mut().resource_mut::<LobbyState>().uses.record(B);
    chooses(&mut app, &[(A, open("A", 1)), (B, open("B", 1))]);
    assert_eq!(cards(&app), [B, A], "the used one stands first");
    assert!(
        !presses(&mut app).contains(&of_card(GatewayPress::Forget, 1)),
        "the way out of the list is in the card's menu"
    );
    press(
        &mut app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Gateway(1))),
    );
    app.update();
    let menu = presses(&mut app);
    for item in [
        GatewayPress::CopyAddress,
        GatewayPress::Default(true),
        GatewayPress::Forget,
    ] {
        assert!(menu.contains(&of_card(item, 1)), "{item:?}");
    }
    press(&mut app, of_card(GatewayPress::CopyAddress, 1));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.clipboard_out.as_deref(), Some(B));
    assert_eq!(state.menu, None, "an item shuts the menu");

    by_menu(&mut app, GatewayPress::Forget, 1);
    assert!(
        labels(&mut app).iter().any(|label| label.contains(B)),
        "the question says which"
    );
    press(&mut app, Press::Shared(SharedPress::CancelDestructive));
    assert_eq!(app.world().resource::<LobbyState>().gateways.len(), 2);
    by_menu(&mut app, GatewayPress::Forget, 1);
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert_eq!(app.world().resource::<LobbyState>().gateways, [A]);
    let settings = app.world().resource::<crate::settings::ClientSettings>();
    assert_eq!(settings.gateways, [A], "and it stays gone");
    assert_eq!(settings.gateway_uses.of(B).count, 0, "with all of it");
}

/// The card the ring is on.
fn at_card(app: &App) -> Option<(&'static str, u16)> {
    focused(app).map(|stop| (stop.id, stop.item))
}

#[test]
fn the_keyboard_goes_by_card_and_by_row_and_in() {
    let mut app = headless();
    clears_a_despawned_focus(&mut app);
    in_a_window(&mut app);
    choosing(&mut app, 5);
    app.update();
    assert_eq!(at_card(&app), Some(("card", 0)), "Enter goes in at once");
    // Two columns: 0 1 / 2 3 / 4 and the way to another one.
    let steps = [
        (KeyCode::ArrowRight, Key::ArrowRight, ("card", 1)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("card", 3)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("add-gateway", 0)),
        (KeyCode::ArrowUp, Key::ArrowUp, ("card", 3)),
        (KeyCode::ArrowRight, Key::ArrowRight, ("card", 4)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("add-gateway", 0)),
    ];
    for (code, logical, want) in steps {
        press_key(&mut app, code, logical, &[]);
        assert_eq!(at_card(&app), Some(want), "{code:?}");
    }
    tab(&mut app, true);
    assert_eq!(at_card(&app).map(|(id, _)| id), Some("card-more"));
    tab(&mut app, true);
    assert_eq!(at_card(&app).map(|(id, _)| id), Some("card"));
    // The dots that Tab goes to are those of the card it comes from.
    press_key(&mut app, KeyCode::ArrowUp, Key::ArrowUp, &[]);
    let (_, here) = at_card(&app).expect("a card");
    tab(&mut app, false);
    assert_eq!(at_card(&app), Some(("card-more", here)));
    tab(&mut app, true);
    assert_eq!(at_card(&app), Some(("card", here)));

    let meant = cards(&app)[usize::from(here)].clone();
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    let state = app.world().resource::<LobbyState>();
    assert!(state.lobby.gateway_chosen());
    assert_eq!(state.gateway, meant);
    settle(&mut app);
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(
        !app.world().resource::<LobbyState>().lobby.gateway_chosen(),
        "Escape is the way back out"
    );
}

/// The keyboard's own way to a card's menu, and back to the card.
#[test]
fn the_context_key_opens_a_card_s_menu_and_escape_shuts_it() {
    let mut app = door((1920.0, 1080.0, InputClass::Pointer));
    let key = |app: &mut App, code: KeyCode, logical: Key| {
        super::steering::typed(app, code, logical, &[]);
        // A menu has the keys once it has been measured and placed.
        for _ in 0..4 {
            app.update();
        }
    };
    choosing(&mut app, 3);
    app.update();
    key(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
    assert_eq!(at_card(&app), Some(("card", 1)));
    key(&mut app, KeyCode::ContextMenu, Key::ContextMenu);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.menu,
        Some(ShellMenu::Gateway(state.gateway_cards()[1]))
    );
    assert_eq!(
        focused(&app).map(|stop| stop.table),
        Some(super::super::orders::MENU.name),
        "the menu has the keys"
    );
    key(&mut app, KeyCode::Escape, Key::Escape);
    assert_eq!(app.world().resource::<LobbyState>().menu, None);
    assert_eq!(at_card(&app), Some(("card", 1)), "and the card again");
}

/// What the menu does may give its card another place: the ring goes back to
/// the card and not to the place, or Enter would go into another gateway.
#[test]
fn the_ring_goes_back_to_the_card_a_menu_has_moved() {
    for dots in [false, true] {
        let mut app = door((1920.0, 1080.0, InputClass::Pointer));
        let key = |app: &mut App, code: KeyCode, logical: Key| {
            super::steering::typed(app, code, logical, &[]);
            for _ in 0..4 {
                app.update();
            }
        };
        chooses(&mut app, &[(A, open("A", 9)), (B, open("B", 1))]);
        app.update();
        assert_eq!(cards(&app), [A, B]);
        key(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
        assert_eq!(at_card(&app), Some(("card", 1)));
        let opener = if dots {
            tab(&mut app, false);
            key(&mut app, KeyCode::Enter, Key::Enter);
            "card-more"
        } else {
            key(&mut app, KeyCode::ContextMenu, Key::ContextMenu);
            "card"
        };
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.menu, Some(ShellMenu::Gateway(1)));
        // Copy the address, and under it: make it the default.
        key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
        key(&mut app, KeyCode::Enter, Key::Enter);
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.menu, None, "an item shuts the menu, by a key, too");
        assert_eq!(cards(&app), [B, A], "it stands first now");
        assert_eq!(at_card(&app), Some((opener, 0)), "and has the ring");
        if !dots {
            key(&mut app, KeyCode::Enter, Key::Enter);
            assert_eq!(app.world().resource::<LobbyState>().gateway, B);
        }
    }
}

/// What was searched for is found; what is saved after that is shown whether
/// or not the search would find it, and has the ring. A gateway the list does
/// not show takes the ring to nowhere, also not later.
#[test]
fn a_gateway_just_saved_is_shown_past_a_search() {
    let mut app = headless();
    clears_a_despawned_focus(&mut app);
    in_a_window(&mut app);
    choosing(&mut app, 6);
    let new = "https://beta.example";
    let search = |app: &mut App, text: &str| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.set_field(Field::GatewaySearch, text);
        app.update();
        app.update();
    };
    search(&mut app, "3.example");
    assert_eq!(cards(&app), ["https://3.example"]);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.set_field(Field::Gateway, new);
    assert_eq!(state.check_gateway().as_deref(), Some(new));
    assert!(state.gateway_answered(new.to_owned(), open("Beta", 1)));
    // The ring stands on it once it has come in.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(20),
    ));
    for _ in 0..15 {
        app.update();
    }
    let place = cards(&app).iter().position(|url| url == new);
    let place = u16::try_from(place.expect("it is shown")).expect("few");
    assert_eq!(at_card(&app), Some(("card", place)));
    assert_eq!(app.world().resource::<LobbyState>().picker.fresh, None);

    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.set_field(Field::GatewaySearch, "3.example");
    state.picker.fresh = Some(new.to_owned());
    app.update();
    app.update();
    assert_eq!(app.world().resource::<LobbyState>().picker.fresh, None);
}

/// A friend's invitation to a table at another gateway leads to the choice, with
/// the ring on that gateway's card. Nobody is taken in there unasked.
#[test]
fn an_invitation_to_another_gateway_rings_its_card() {
    let mut app = headless();
    clears_a_despawned_focus(&mut app);
    in_a_window(&mut app);
    choosing(&mut app, 4);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert!(state.select_gateway(0));
    app.update();
    assert!(app.world().resource::<LobbyState>().lobby.gateway_chosen());

    let there = "https://2.example";
    let mut asks = app.world_mut().resource_mut::<ChatJoins>();
    asks.0.push(ChatJoin::Elsewhere(there.to_owned()));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(20),
    ));
    for _ in 0..15 {
        app.update();
    }
    let place = cards(&app).iter().position(|url| url == there);
    let place = u16::try_from(place.expect("it is shown")).expect("few");
    assert_ne!(place, 0, "the ring would stand on the first card anyway");
    assert_eq!(at_card(&app), Some(("card", place)));
    assert!(!app.world().resource::<LobbyState>().lobby.gateway_chosen());
}

/// A touch keyboard's action key does what Enter does here: from the search
/// it goes into the first card found, from the field for an address it asks
/// that address. Neither submits a form that is not there.
#[test]
fn a_touch_keyboard_s_action_key_is_enter() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = headless();
    let submits = |app: &mut App, field: Field, text: &str| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.focus_on(field);
        state.lobby.set_field(field, text);
        app.world_mut()
            .run_system_once(
                |mut state: ResMut<LobbyState>,
                 mut prefs: ResMut<crate::prefs::Prefs>,
                 mailbox: Res<Mailbox>| {
                    super::super::systems::submit(&mut state, &mut prefs, &mailbox);
                },
            )
            .expect("the action key");
    };
    choosing(&mut app, 6);
    submits(&mut app, Field::GatewaySearch, "3.example");
    let state = app.world().resource::<LobbyState>();
    assert_ne!(state.lobby.tone(), Tone::Refusal);
    assert!(state.lobby.gateway_chosen());
    assert_eq!(state.gateway, "https://3.example");

    choosing(&mut app, 6);
    // Not an address, so that nothing is asked for it: it says so.
    submits(&mut app, Field::Gateway, "ftp://nowhere");
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.lobby.status(),
        Phrase::GatewayUrlInvalid.text(Lang::En)
    );
}

/// A finger that rests on a card opens its menu and does not go in; one that
/// taps goes in. The mouse's other button does what the resting finger does.
#[test]
fn a_resting_finger_opens_the_menu_and_a_tap_goes_in() {
    use bevy::picking::pointer::PointerId;
    use std::time::Duration;
    let click = |app: &mut App, pointer, button, held| {
        let card = press_target(app, Press::Front(FrontPress::SelectGateway(0)));
        let mut click = aimed(
            card,
            crate::test_pointer::Click {
                button,
                hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                duration: Duration::from_millis(held),
                count: 1,
            },
        );
        click.pointer.id = pointer;
        app.world_mut().write_message(click);
        app.update();
        app.update();
    };
    let finger = PointerId::Touch(1);
    for (pointer, button, held, menu) in [
        (finger, PointerButton::Primary, 600, true),
        (finger, PointerButton::Primary, 60, false),
        (PointerId::Mouse, PointerButton::Secondary, 60, true),
        // A slow click of a mouse is a click.
        (PointerId::Mouse, PointerButton::Primary, 600, false),
    ] {
        let mut app = headless();
        choosing(&mut app, 2);
        click(&mut app, pointer, button, held);
        let state = app.world().resource::<LobbyState>();
        let told = format!("{pointer:?} {button:?} {held} ms");
        assert_eq!(state.menu == Some(ShellMenu::Gateway(0)), menu, "{told}");
        assert_eq!(state.lobby.gateway_chosen(), !menu, "{told}");
    }
}

/// A long list keeps its height and scrolls in it; what the keyboard reaches
/// is brought into sight.
#[test]
fn a_long_list_scrolls_in_a_frame_that_keeps_its_height() {
    let mut app = door((1920.0, 1080.0, InputClass::Pointer));
    let list = |app: &mut App| {
        app.world_mut()
            .query::<(&Scrollable, &ComputedNode, &ScrollPosition)>()
            .iter(app.world())
            .find(|(list, ..)| list.0 == List::Gateways)
            .map(|(_, node, at)| (node.size().y, at.y))
    };
    let lays = |app: &mut App, many| {
        choosing(app, many);
        for _ in 0..4 {
            app.update();
        }
        list(app)
    };
    let shown = super::super::gateway::ROWS_IN_SIGHT * 2;
    assert_eq!(
        lays(&mut app, shown),
        None,
        "a list that fits does not scroll"
    );
    let (eight, _) = lays(&mut app, 8).expect("a list");
    let (twelve, at) = lays(&mut app, 12).expect("a list");
    assert!((eight - twelve).abs() < 0.5 && eight > 0.0);
    assert!(at.abs() < 0.5);
    let walks = |app: &mut App, code: KeyCode, logical: Key| -> Vec<(Option<u16>, f32)> {
        (0..5)
            .map(|_| {
                super::steering::typed(app, code, logical.clone(), &[]);
                app.update();
                let here = at_card(app).map(|(_, item)| item);
                (here, list(app).expect("a list").1)
            })
            .collect()
    };
    let down = walks(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    let bottom = down[4].1;
    assert!(
        bottom > 200.0,
        "the last row is brought into sight: {down:?}"
    );
    let up = walks(&mut app, KeyCode::ArrowUp, Key::ArrowUp);
    assert!(up[4].1 < 1.0, "and the first again: {up:?}");
}

/// On a phone what adds a gateway stands under the last card, in the list
/// that scrolls. Tab goes to it past the cards, and it is brought into sight.
#[test]
fn what_adds_a_gateway_is_brought_into_sight() {
    use crate::shellkit::header::testing::bounds;
    let mut app = door((844.0, 390.0, InputClass::Touch));
    choosing(&mut app, 12);
    for _ in 0..4 {
        app.update();
    }
    super::steering::typed(&mut app, KeyCode::ArrowRight, Key::ArrowRight, &[]);
    for _ in 0..3 {
        if at_card(&app).is_some_and(|(id, _)| id == "add-gateway") {
            break;
        }
        super::steering::typed(&mut app, KeyCode::Tab, Key::Tab, &[]);
    }
    assert_eq!(at_card(&app).map(|(id, _)| id), Some("add-gateway"));
    app.update();
    app.update();
    let add = app
        .world()
        .resource::<bevy::input_focus::InputFocus>()
        .get()
        .expect("it has the ring");
    let world = app.world_mut();
    let list = world
        .query::<(Entity, &Scrollable)>()
        .iter(world)
        .find(|(_, list)| list.0 == List::Gateways)
        .map(|(list, _)| list)
        .expect("a list that scrolls");
    let (add, list) = (bounds(world, add), bounds(world, list));
    assert!(
        add.min.y >= list.min.y - 0.5 && add.max.y <= list.max.y + 0.5,
        "{add:?} in {list:?}"
    );
}

/// The longest menu a card can have fits every phone: it is no higher than
/// the window, and what the keyboard reaches in it is brought into sight.
#[test]
fn the_longest_menu_of_a_card_fits_a_phone() {
    use crate::shellkit::TextSize;
    use crate::shellkit::header::testing::bounds;
    let long = "https://a-gateway-with-a-long-name.somebody-s-own-domain.example:28443/baylee";
    let Probe::Known(info) = of_view(baylee_view::VIEW_VERSION + 1) else {
        unreachable!()
    };
    let says = Probe::Known(GatewayInfo {
        name: Some("The gateway of the long winter evenings by the fire".to_owned()),
        players_online: Some(1234),
        games_running: Some(321),
        rooms_waiting: Some(56),
        ranked: true,
        ..info
    });
    let mut wrong = Vec::new();
    for (wide, high) in [(844.0, 390.0), (720.0, 450.0), (667.0, 375.0)] {
        for step in [TextSize::M, TextSize::Xl] {
            let mut app = door((wide, high, InputClass::Touch));
            app.insert_resource(crate::settings::ClientSettings {
                text_size: step,
                ..default()
            });
            for lang in Lang::ALL {
                crate::face::testing::speak(&mut app, lang);
                app.world_mut().resource_mut::<LobbyState>().menu = None;
                chooses(&mut app, &[(long, says.clone()), (A, open("A", 1))]);
                let mut state = app.world_mut().resource_mut::<LobbyState>();
                state.picker.millis.insert(long.to_owned(), 1234);
                state.lobby.set_lang(lang);
                state.menu = Some(ShellMenu::Gateway(0));
                for _ in 0..4 {
                    app.update();
                }
                let last = |app: &mut App| {
                    let world = app.world_mut();
                    world
                        .query::<(Entity, &crate::shellkit::focus::Stop)>()
                        .iter(world)
                        .filter(|(_, stop)| stop.table == super::super::orders::MENU.name)
                        .max_by_key(|(_, stop)| stop.item)
                        .map(|(item, _)| item)
                        .expect("a menu")
                };
                let item = last(&mut app);
                let world = app.world_mut();
                let menu = world.get::<ChildOf>(item).expect("the menu").parent();
                let at = bounds(world, menu);
                let told = format!("{wide}x{high} {step:?} {lang:?}");
                let clear = 5.0;
                if at.min.y < clear || at.max.y > high - clear || at.min.x < 0.0 || at.max.x > wide
                {
                    wrong.push(format!("{told}: {} high, at {at:?}", at.height()));
                    continue;
                }
                super::steering::typed(&mut app, KeyCode::ArrowUp, Key::ArrowUp, &[]);
                app.update();
                app.update();
                let item = last(&mut app);
                let focus = app.world().resource::<bevy::input_focus::InputFocus>();
                assert_eq!(focus.get(), Some(item), "{told}: Up is the last of it");
                let world = app.world_mut();
                let menu = world.get::<ChildOf>(item).expect("the menu").parent();
                let (item, menu) = (bounds(world, item), bounds(world, menu));
                if item.min.y < menu.min.y - 0.5 || item.max.y > menu.max.y + 0.5 {
                    wrong.push(format!("{told}: {item:?} in {menu:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every sentence and every number stands whole in its card, in every
/// language, at a desk and on a phone: with the largest text and on a small
/// one, too, where the cards stand one under the other.
#[test]
fn every_language_fits_the_cards() {
    use crate::shellkit::TextSize;
    use crate::shellkit::header::testing::bounds;
    let theirs = baylee_view::VIEW_VERSION;
    let busy = |ranked| {
        let Probe::Known(info) = open("Sanctuary", 1234) else {
            unreachable!()
        };
        Probe::Known(GatewayInfo {
            games_running: Some(321),
            rooms_waiting: Some(56),
            ranked,
            ..info
        })
    };
    let states = [
        (PINNED, busy(true)),
        (B, of_view(theirs + 1)),
        (C, of_view(theirs - 1)),
        ("https://older.example", Probe::Older),
        ("https://down.example", Probe::Silent),
    ];
    let mut wrong = Vec::new();
    for (shape, step) in [
        ((1920.0, 1080.0, InputClass::Pointer), TextSize::M),
        ((844.0, 390.0, InputClass::Touch), TextSize::M),
        ((844.0, 390.0, InputClass::Touch), TextSize::Xl),
        ((720.0, 450.0, InputClass::Touch), TextSize::M),
    ] {
        let mut app = door(shape);
        app.insert_resource(crate::settings::ClientSettings {
            text_size: step,
            ..default()
        });
        app.world_mut()
            .resource_mut::<LobbyState>()
            .uses
            .record(PINNED);
        for lang in Lang::ALL {
            crate::face::testing::speak(&mut app, lang);
            app.world_mut()
                .resource_mut::<LobbyState>()
                .lobby
                .set_lang(lang);
            chooses(&mut app, &states);
            for _ in 0..4 {
                app.update();
            }
            let world = app.world_mut();
            let cells: Vec<Entity> = world
                .query::<(Entity, &Press)>()
                .iter(world)
                .filter(|(_, press)| matches!(press, Press::Front(FrontPress::SelectGateway(_))))
                .map(|(card, _)| card)
                .collect();
            assert_eq!(cells.len(), states.len());
            let texts: Vec<(Entity, String)> = world
                .query::<(Entity, &Text)>()
                .iter(world)
                .map(|(text, words)| (text, words.0.clone()))
                .collect();
            for card in cells {
                let place = bounds(world, card);
                for (text, words) in &texts {
                    let mut above = Some(*text);
                    while let Some(at) = above.filter(|at| *at != card) {
                        above = world.get::<ChildOf>(at).map(ChildOf::parent);
                    }
                    if above.is_none() {
                        continue;
                    }
                    let at = bounds(world, *text);
                    let inside = at.min.x >= place.min.x - 0.5
                        && at.min.y >= place.min.y - 0.5
                        && at.max.x <= place.max.x + 0.5
                        && at.max.y <= place.max.y + 0.5;
                    if !inside {
                        wrong.push(format!(
                            "{lang:?} {shape:?} {step:?} {words:?}: {at:?} in {place:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A card's menu says each count in one piece and inside its panel, in every
/// language: a number never stands in a line without its word.
#[test]
fn a_menu_s_counts_stand_whole() {
    use crate::shellkit::TextSize;
    use crate::shellkit::header::testing::bounds;
    let Probe::Known(info) = open("Sanctuary", 1234) else {
        unreachable!()
    };
    let busy = Probe::Known(GatewayInfo {
        games_running: Some(321),
        rooms_waiting: Some(56),
        ranked: true,
        ..info
    });
    let mut wrong = Vec::new();
    for (shape, step) in [
        ((1920.0, 1080.0, InputClass::Pointer), TextSize::M),
        ((844.0, 390.0, InputClass::Touch), TextSize::M),
        ((844.0, 390.0, InputClass::Touch), TextSize::Xl),
    ] {
        let mut app = door(shape);
        app.insert_resource(crate::settings::ClientSettings {
            text_size: step,
            ..default()
        });
        for lang in Lang::ALL {
            crate::face::testing::speak(&mut app, lang);
            chooses(&mut app, &[(PINNED, busy.clone())]);
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.set_lang(lang);
            state.menu = Some(ShellMenu::Gateway(0));
            for _ in 0..4 {
                app.update();
            }
            let world = app.world_mut();
            let texts: Vec<(Entity, String)> = world
                .query::<(Entity, &Text)>()
                .iter(world)
                .map(|(text, words)| (text, words.0.clone()))
                .collect();
            for (phrase, count) in [
                (Phrase::GatewayOnlinePlayers, 1234),
                (Phrase::GatewayWaitingLabel, 56),
                (Phrase::GatewayRunningLabel, 321),
            ] {
                let count = format!("{}: {}", phrase.text(lang), lang.grouped(count));
                let said = texts.iter().find(|(_, words)| words.starts_with(&count));
                let Some((said, _)) = said else {
                    wrong.push(format!("{lang:?} {shape:?}: no {count:?}"));
                    continue;
                };
                let row = world.get::<ChildOf>(*said).expect("its row").parent();
                let head = world.get::<ChildOf>(row).expect("the menu").parent();
                let (at, place) = (bounds(world, *said), bounds(world, head));
                if at.width() < 1.0 || at.min.x < place.min.x || at.max.x > place.max.x {
                    wrong.push(format!(
                        "{lang:?} {shape:?} {step:?} {count:?}: {at:?} in {place:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// On a phone the title and the search stay, the cards scroll under them, and
/// the panel ends over the legal line: for few and for many gateways, at
/// every text step. The controls beside it stay in their row.
#[test]
fn a_phone_s_panel_ends_over_the_legal_line() {
    use super::super::front::FrontCard;
    use crate::shellkit::TextSize;
    use crate::shellkit::header::testing::bounds;
    let mut told = Vec::new();
    for shape in [
        (844.0, 390.0, InputClass::Touch),
        (915.0, 412.0, InputClass::Touch),
        (720.0, 450.0, InputClass::Touch),
    ] {
        for step in [TextSize::S, TextSize::M, TextSize::Xl] {
            let mut app = door(shape);
            app.insert_resource(crate::settings::ClientSettings {
                text_size: step,
                ..default()
            });
            for many in [0, 1, 4, 5, 6, 20] {
                choosing(&mut app, many);
                for _ in 0..40 {
                    app.update();
                }
                let world = app.world_mut();
                let panel = world
                    .query_filtered::<Entity, With<FrontCard>>()
                    .single(world)
                    .expect("one panel");
                let notices: Vec<Entity> = world
                    .query::<(Entity, &crate::shellkit::focus::Stop)>()
                    .iter(world)
                    .filter(|(_, stop)| stop.id == "notice")
                    .map(|(at, _)| at)
                    .collect();
                assert!(!notices.is_empty(), "the legal line");
                let page = world
                    .query::<(&Scrollable, &ComputedNode)>()
                    .iter(world)
                    .find(|(list, _)| list.0 == List::Table)
                    .map(|(_, node)| node.content_size.y - node.size().y)
                    .expect("the page");
                if page > 1.0 {
                    told.push(format!(
                        "{shape:?} {step:?} {many}: the page scrolls {page}"
                    ));
                }
                let panel = bounds(world, panel);
                let controls: Vec<Entity> = world
                    .query::<(Entity, &crate::shellkit::focus::Stop)>()
                    .iter(world)
                    .filter(|(_, stop)| ["music", "settings", "quit"].contains(&stop.id))
                    .map(|(at, _)| at)
                    .collect();
                let controls: Vec<Rect> =
                    controls.into_iter().map(|at| bounds(world, at)).collect();
                let one = controls.iter().all(|at| {
                    (at.center().y - controls[0].center().y).abs() < 1.0
                        && at.min.x >= 0.0
                        && at.max.x <= panel.min.x
                });
                if !one || controls.len() != 3 {
                    told.push(format!("{shape:?} {step:?} {many}: controls {controls:?}"));
                }
                for notice in notices {
                    let notice = bounds(world, notice);
                    if panel.max.y > notice.min.y || panel.min.y < 0.0 {
                        told.push(format!(
                            "{shape:?} {step:?} {many}: {panel:?} over {notice:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(told.is_empty(), "{}", told.join("\n"));
}

/// The legal line at a phone's foot is one row in every language: the panel
/// over it counts on that.
#[test]
fn a_phone_s_legal_line_is_one_row() {
    use crate::shellkit::TextSize;
    use crate::shellkit::header::testing::bounds;
    let mut told = Vec::new();
    for (step, lang) in [TextSize::S, TextSize::Xl]
        .into_iter()
        .flat_map(|step| Lang::ALL.map(|lang| (step, lang)))
    {
        let mut app = door((844.0, 390.0, InputClass::Touch));
        crate::face::testing::speak(&mut app, lang);
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .set_lang(lang);
        app.insert_resource(crate::settings::ClientSettings {
            text_size: step,
            ..default()
        });
        choosing(&mut app, 9);
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let links: Vec<Entity> = world
            .query::<(Entity, &crate::shellkit::focus::Stop)>()
            .iter(world)
            .filter(|(_, stop)| ["notice", "source"].contains(&stop.id))
            .map(|(at, _)| at)
            .collect();
        let links: Vec<Rect> = links.into_iter().map(|at| bounds(world, at)).collect();
        let one = (links[0].min.y - links[1].min.y).abs() < 0.5
            && links
                .iter()
                .all(|link| link.min.x >= 0.0 && link.max.x <= 844.0);
        if !one || links.len() != 2 {
            told.push(format!("{lang:?} {step:?}: the line in {links:?}"));
        }
    }
    assert!(told.is_empty(), "{}", told.join("\n"));
}

/// The header's menu says that the gateway is silent; a toast over it would
/// say it again. With the menu shut it is news.
#[test]
fn a_menu_that_says_it_needs_no_toast() {
    use super::super::header::HeaderMenu;
    let mut app = headless();
    chooses(&mut app, &[(A, open("A", 1))]);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state
        .lobby
        .apply(baylee_client_core::lobby::LobbyEvent::GatewayLost);
    assert!(!state.menu_says_it());
    state.header_menu = Some(HeaderMenu::Gateway);
    assert!(state.menu_says_it());
    state.header_menu = Some(HeaderMenu::Bell);
    assert!(!state.menu_says_it());
}
