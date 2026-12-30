//! Who gets into a pod: with a password, with a friend's invite, and in front
//! of a gateway from before there were either.
use super::super::fixture::{INVITE, OTHER, PASSWORD};
use super::*;
use crate::lobby::tests::front_keys::press_key;
use crate::lobby::{ChatJoin, ChatJoins, Door, Field};
use bevy::input::keyboard::Key;

const JOIN: fn(u64) -> Press = |version| Press::Draft(Action::Join(0, version));

fn typed(app: &mut App, password: &str) {
    let mut state = lobby_mut(app);
    assert_eq!(state.lobby.focus(), Field::RoomPassword);
    state.lobby.set_field(Field::RoomPassword, password);
}

/// The door with one pod another player locked, as the list tells it.
fn locked() -> (App, Pod) {
    let pod = Pod::default();
    pod.invite("Dominaria");
    pod.lock();
    let mut app = desk_at(Some(&pod));
    read(&mut app);
    press(&mut app, Press::Draft(Action::Tab(Tab::Pods)));
    app.update();
    (app, pod)
}

fn read(app: &mut App) {
    press(app, Press::Draft(Action::Refresh));
    app.update();
}

fn asked_to_join(pod: &Pod) -> Vec<(Option<String>, Option<String>)> {
    let joins = pod.asked().into_iter().filter_map(|asked| match asked {
        DraftRequest::Join {
            password, invite, ..
        } => Some((password, invite)),
        _ => None,
    });
    joins.collect()
}

fn ask(app: &mut App) {
    let version = lobby(app).draft.version;
    press(app, JOIN(version));
    app.update();
}

#[test]
fn a_locked_pod_asks_for_its_password_until_it_is_right() {
    let (mut app, pod) = locked();
    ask(&mut app);
    assert!(said(&mut app).contains("Password protected"));
    assert!(asked_to_join(&pod).is_empty(), "nothing was typed yet");
    typed(&mut app, "guess");
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    app.update();
    assert_eq!(asked_to_join(&pod), [(Some("guess".into()), None)]);
    assert!(said(&mut app).contains("wrong password"));
    assert!(said(&mut app).contains("Password protected"), "still open");
    typed(&mut app, PASSWORD);
    press(&mut app, Press::Draft(Action::Unlock));
    app.update();
    let state = lobby(&app);
    assert_eq!(state.draft.data.current.as_ref().unwrap().room.id, OTHER);
    assert_eq!(state.lobby.field(Field::RoomPassword), "", "not kept");
    assert!(state.draft.door.asks.is_none());
}

#[test]
fn too_many_wrong_passwords_name_the_invite_as_the_way_in() {
    let (mut app, _) = locked();
    ask(&mut app);
    for _ in 0..9 {
        typed(&mut app, "guess");
        press(&mut app, Press::Draft(Action::Unlock));
        app.update();
    }
    assert!(said(&mut app).contains("ask to be invited"));
}

#[test]
fn escape_takes_back_the_question_and_what_was_typed() {
    let (mut app, pod) = locked();
    ask(&mut app);
    typed(&mut app, PASSWORD);
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    app.update();
    let state = lobby(&app);
    assert!(state.draft.door.asks.is_none());
    assert!(state.draft.visible(state), "the page itself stays");
    assert_eq!(state.lobby.field(Field::RoomPassword), "");
    assert!(asked_to_join(&pod).is_empty());
}

#[test]
fn a_pod_that_goes_away_takes_its_question_along() {
    let (mut app, _) = locked();
    ask(&mut app);
    answer(&mut app, What::Read, Ok(DraftLobby::default()));
    assert!(lobby(&app).draft.door.asks.is_none());
    assert!(said(&mut app).contains("The pod was closed."));
}

/// The password goes out with a new pod, and only to a gateway that takes it:
/// an older one would refuse the whole request.
#[test]
fn a_new_pod_is_locked_where_the_gateway_has_doors() {
    for older in [false, true] {
        let pod = Pod::default();
        if older {
            pod.older();
        }
        let mut app = desk_at(Some(&pod));
        read(&mut app);
        let boxed = Press::Shared(SharedPress::Focus(Field::RoomPassword));
        press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
        press(&mut app, Press::Draft(Action::AllSets));
        app.update();
        assert_eq!(presses(&mut app).contains(&boxed), !older);
        lobby_mut(&mut app)
            .lobby
            .set_field(Field::RoomPassword, PASSWORD);
        press(&mut app, Press::Draft(Action::Create));
        app.update();
        let sent = pod.asked().into_iter().find_map(|asked| match asked {
            DraftRequest::Create { password, .. } => Some(password),
            _ => None,
        });
        assert_eq!(sent.as_deref(), Some(if older { "" } else { PASSWORD }));
        assert_eq!(lobby(&app).lobby.field(Field::RoomPassword), "");
        assert_eq!(lobby(&app).draft_takes_friends().is_some(), !older);
        app.update();
        let friends = said(&mut app).contains("Invite a friend");
        assert!(!friends, "there is no chat here, so no list to open");
    }
}

/// The button in the waiting pod is the one that opens the list of friends,
/// and it stands there for whoever has such a list.
#[test]
fn whoever_has_friends_can_open_their_list_from_the_pod() {
    use crate::social::{OsEntropy, SocialHost, drawer::DrawerPress};
    use baylee_client_core::social::{ChatPrefs, Me, Social};
    for guest in [false, true] {
        let pod = Pod::default();
        let mut app = desk_at(Some(&pod));
        read(&mut app);
        let me = Me {
            tag: "AB12".into(),
            handle: "Alice#AB12".into(),
            guest,
            gateway: "https://example.test".into(),
        };
        let mut host = SocialHost::default();
        let prefs = ChatPrefs::default();
        host.machine = Some(Social::start(me, None, None, prefs, 1_000, &mut OsEntropy).0);
        app.insert_resource(host);
        press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
        press(&mut app, Press::Draft(Action::AllSets));
        press(&mut app, Press::Draft(Action::Create));
        for _ in 0..3 {
            app.update();
        }
        let mut doors = app.world_mut().query::<&DrawerPress>();
        let opens = doors
            .iter(app.world())
            .any(|press| *press == DrawerPress::Toggle);
        assert_eq!(opens, !guest);
    }
}

#[test]
fn an_accepted_invite_opens_the_page_and_the_locked_pod() {
    let (mut app, pod) = locked();
    press(&mut app, Press::Draft(Action::Close));
    lobby_mut(&mut app).read_book(crate::lobby::Chapter::Decks);
    app.update();
    let join = ChatJoin::Draft(OTHER.into(), Door::Invite(INVITE.into()));
    app.world_mut().resource_mut::<ChatJoins>().0.push(join);
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(asked_to_join(&pod), [(None, Some(INVITE.into()))]);
    let state = lobby(&app);
    assert!(state.draft.visible(state));
    assert!(state.draft.data.current.is_some());
}

/// The pod an invite leads to is on no list once it is full or has begun, so
/// the page has to say why nothing came of it.
#[test]
fn an_invite_that_came_too_late_is_said() {
    let pod = Pod::default();
    let mut app = desk_at(Some(&pod));
    let join = ChatJoin::Draft(OTHER.into(), Door::Invite(INVITE.into()));
    app.world_mut().resource_mut::<ChatJoins>().0.push(join);
    for _ in 0..4 {
        app.update();
    }
    assert!(said(&mut app).contains("The pod is full."));
}
