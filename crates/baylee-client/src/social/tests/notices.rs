//! What comes up by itself, with a session behind it: it waits while the
//! player owes the table a decision, it is gone once it was read elsewhere,
//! and the bell's lines lead where the cards do.

use baylee_client_core::notices::{About, Kind, Level};
use baylee_client_core::social::{ChatTab, Intent, TabFilter};
use bevy::prelude::*;

use super::older::{FIRST, hear, rig, sit};
use super::pane::Rig;
use crate::lobby::LobbyState;
use crate::notices::{self, NoticePress, Notices, What};
use crate::social::{ChatUi, SocialHost, UiAsk, waiting};
use crate::ui_button::testing;
use crate::{Duel, DuelPhase};

/// Signed in, with the lane; at a table when `playing`.
fn with_the_lane(playing: bool) -> Rig {
    let mut rig = rig();
    notices::install(&mut rig.app);
    if playing {
        let world = rig.app.world_mut();
        world.insert_resource(crate::settings::ClientSettings::default());
        world.insert_resource(Duel::default());
        world
            .resource_mut::<NextState<DuelPhase>>()
            .set(DuelPhase::Playing);
        sit(&mut rig, Some(FIRST));
    }
    rig.frames(4);
    rig
}

/// The bodies of the cards that can be seen.
fn cards(rig: &mut Rig) -> Vec<Entity> {
    rig.app
        .world_mut()
        .query::<(Entity, &NoticePress)>()
        .iter(rig.app.world())
        .filter_map(|(e, p)| matches!(p, NoticePress::Open(_)).then_some(e))
        .collect()
}

fn whispers(rig: &Rig) -> u32 {
    rig.machine()
        .unread_where(&TabFilter::standard(ChatTab::Private))
        .0
}

/// The question a player is asked, or none.
fn ask(rig: &mut Rig, asked: bool) {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    view.awaiting = Some(if asked {
        view.seat
    } else {
        baylee_core::ids::PlayerId::new(1)
    });
    rig.app.world_mut().resource_mut::<Duel>().view = Some(view);
}

#[test]
fn a_quick_reply_keeps_the_draft_and_sends_a_slash_literally() {
    let mut rig = with_the_lane(false);
    rig.composer_says("unfinished thought");
    rig.bob_says("hello");
    rig.frames(2);
    let about = waiting(rig.machine(), baylee_client_core::Lang::En)
        .remove(0)
        .about;
    let About::Chat(conv) = about else {
        panic!("whisper")
    };
    let reply = rig
        .app
        .world_mut()
        .query::<(Entity, &NoticePress)>()
        .iter(rig.app.world())
        .find_map(|(e, p)| matches!(p, NoticePress::Reply(_)).then_some(e))
        .expect("reply button");
    testing::click(&mut rig.app, reply);
    rig.ui()
        .reply
        .as_mut()
        .expect("answer field")
        .words
        .insert("/leave");
    rig.app
        .world_mut()
        .resource_scope(|world, mut host: Mut<SocialHost>| {
            notices::answer(&mut host, &mut world.resource_mut::<ChatUi>());
        });
    let machine = rig.machine();
    assert_eq!(machine.composer().text(), "unfinished thought");
    // Bob's fixture uses a fixed clock. Alice's local echo may precede his
    // line, so identify it by author in the addressed conversation.
    let own: Vec<_> = machine
        .conversation(&conv)
        .unwrap()
        .lines
        .iter()
        .filter(|line| line.from_tag() == Some(machine.me().tag.as_str()))
        .map(|line| line.body().unwrap().text.as_str())
        .collect();
    assert_eq!(own, ["/leave"]);
    assert!(rig.ui().reply.is_none());
}

#[test]
fn a_whisper_waits_until_the_player_has_decided() {
    let mut rig = with_the_lane(true);
    ask(&mut rig, true);
    rig.frames(2);
    rig.bob_says("psst");
    // Longer than a notice stands: it does not run out unseen.
    rig.frames(60 * 15);
    assert!(
        cards(&mut rig).is_empty(),
        "nothing comes up over a decision"
    );
    assert_eq!(whispers(&rig), 1, "it is counted");
    ask(&mut rig, false);
    rig.frames(2);
    assert_eq!(cards(&mut rig).len(), 1, "and shown once it is answered");
}

#[test]
fn a_sheet_of_the_chats_is_read_in_peace() {
    let mut rig = with_the_lane(false);
    rig.ui().sheet = Some(crate::social::sheet::Sheet::Privacy);
    rig.bob_says("psst");
    rig.frames(3);
    assert!(cards(&mut rig).is_empty());
    rig.ui().sheet = None;
    rig.frames(2);
    assert_eq!(cards(&mut rig).len(), 1);
}

#[test]
fn read_in_the_chat_it_is_gone_from_the_lane_and_the_bell() {
    let mut rig = with_the_lane(false);
    rig.bob_says("psst");
    rig.frames(2);
    assert_eq!(cards(&mut rig).len(), 1);
    assert_eq!(
        waiting(rig.machine(), baylee_client_core::Lang::En).len(),
        1
    );
    rig.open_by_door();
    rig.frames(3);
    assert_eq!(whispers(&rig), 0);
    assert!(cards(&mut rig).is_empty());
    assert!(waiting(rig.machine(), baylee_client_core::Lang::En).is_empty());
}

#[test]
fn a_card_and_a_line_of_the_bell_lead_to_the_same_conversation() {
    let mut rig = with_the_lane(false);
    rig.bob_says("psst");
    rig.frames(2);
    let line = waiting(rig.machine(), baylee_client_core::Lang::En).remove(0);
    let About::Chat(conv) = line.about.clone() else {
        panic!("a whisper is a conversation: {:?}", line.about);
    };
    assert_eq!(line.text, "Bob", "it is called by its other side");
    let asks =
        |rig: &mut Rig| std::mem::take(&mut rig.app.world_mut().resource_mut::<SocialHost>().asks);
    // The card first: the open bell takes it off the screen.
    let card = cards(&mut rig)[0];
    testing::click(&mut rig.app, card);
    assert_eq!(asks(&mut rig), [UiAsk::Open(conv.clone())]);
    let button = rig
        .app
        .world_mut()
        .spawn((
            crate::ui_button::UiButton,
            Node::default(),
            NoticePress::Go(line.about),
        ))
        .id();
    rig.app.world_mut().resource_mut::<LobbyState>().header_menu =
        Some(crate::lobby::HeaderMenu::Bell);
    testing::click(&mut rig.app, button);
    assert_eq!(asks(&mut rig), [UiAsk::Open(conv)]);
    let lobby = rig.app.world().resource::<LobbyState>();
    assert!(lobby.header_menu.is_none(), "the list has done its work");
}

#[test]
fn the_chat_in_front_of_the_player_raises_nothing() {
    let mut rig = with_the_lane(false);
    rig.bob_says("first");
    rig.open_by_door();
    rig.frames(3);
    rig.bob_says("second");
    rig.frames(3);
    assert_eq!(whispers(&rig), 0);
    assert!(cards(&mut rig).is_empty());
}

/// Baylee on a second screen, the player writing elsewhere: the open chat
/// shows the line, so no card says it again, but it still counts.
#[test]
fn without_the_focus_the_open_chat_raises_no_card_and_takes_its_own_away() {
    let mut rig = with_the_lane(false);
    rig.bob_says("first");
    rig.frames(2);
    assert_eq!(cards(&mut rig).len(), 1);
    {
        let world = rig.app.world_mut();
        let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
        window.focused = false;
    }
    rig.frames(2);
    rig.open_by_door();
    rig.frames(3);
    assert!(cards(&mut rig).is_empty(), "its chat stands open");
    rig.bob_says("second");
    rig.frames(3);
    assert!(cards(&mut rig).is_empty());
    assert!(whispers(&rig) > 0, "not read yet: nobody is looking");
}

#[test]
fn the_bell_quotes_the_last_unread_message_only_when_allowed() {
    let mut rig = with_the_lane(false);
    rig.bob_says("first");
    rig.bob_says("second");
    rig.frames(2);
    let lang = baylee_client_core::Lang::En;
    let recent = waiting(rig.machine(), lang).remove(0);
    assert_eq!(recent.detail.as_deref(), Some("second"));
    assert_eq!(recent.unread, 2);
    {
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        let mut prefs = host.machine().unwrap().prefs().clone();
        prefs.toast_text = false;
        host.act(Intent::SetPrefs(prefs));
    }
    let private = waiting(rig.machine(), lang).remove(0);
    assert_eq!(recent.at, private.at);
    assert_eq!(private.unread, 2);
    assert!(!private.detail.unwrap().contains("second"));
}

#[test]
fn a_kind_switched_off_is_only_counted() {
    let mut rig = with_the_lane(false);
    {
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        let mut prefs = host.machine().unwrap().prefs().clone();
        prefs.notices.set(Kind::Personal, Level::Off);
        host.act(Intent::SetPrefs(prefs));
    }
    rig.bob_says("psst");
    rig.frames(3);
    assert!(cards(&mut rig).is_empty());
    assert_eq!(whispers(&rig), 1);
    assert_eq!(
        waiting(rig.machine(), baylee_client_core::Lang::En).len(),
        1
    );
}

/// Somebody else's question holds nothing back.
#[test]
fn a_watched_game_and_a_replay_ask_nothing_of_the_player() {
    let mut rig = with_the_lane(true);
    ask(&mut rig, true);
    let mut duel = rig.app.world_mut().resource_mut::<Duel>();
    assert!(notices::asked(&duel).is_some());
    duel.watching = true;
    assert_eq!(notices::asked(&duel), None);
}

/// A game found cannot wait, and trouble may be about the answer itself.
#[test]
fn a_game_found_comes_through_a_decision() {
    let mut rig = with_the_lane(true);
    ask(&mut rig, true);
    rig.app
        .world_mut()
        .resource_mut::<LobbyState>()
        .ranked_found = Some(uuid::Uuid::from_u128(1));
    rig.frames(3);
    let notices = rig.app.world().resource::<Notices>();
    let up: Vec<_> = notices.lane.up(true).map(|i| i.about.clone()).collect();
    assert_eq!(up, [About::Ranked]);
    let crosses = rig
        .app
        .world_mut()
        .query::<&NoticePress>()
        .iter(rig.app.world())
        .count();
    assert_eq!(crosses, 1, "it stands, with its cross");

    rig.app
        .world_mut()
        .resource_mut::<LobbyState>()
        .ranked_found = None;
    rig.frames(2);
    assert!(
        rig.app.world().resource::<Notices>().lane.is_empty(),
        "called off, it goes with its match"
    );
}

/// A ranked match that goes on with one of its two hosts says so at its table,
/// once, and takes it back when there are two again.
#[test]
fn a_match_on_one_host_says_so_at_its_table() {
    let id = uuid::Uuid::from_u128(5);
    let on_one_host = |rig: &mut Rig, alone| {
        let mut lobby = rig.app.world_mut().resource_mut::<LobbyState>();
        lobby.ranked_net.in_a_match(id, alone);
        rig.frames(3);
        let lane = &rig.app.world().resource::<Notices>().lane;
        lane.up(true)
            .filter(|item| item.what == What::OneHost)
            .count()
    };
    let mut rig = with_the_lane(true);
    ask(&mut rig, true);
    assert_eq!(on_one_host(&mut rig, false), 0);
    assert_eq!(on_one_host(&mut rig, true), 1);
    rig.frames(60 * 15);
    assert_eq!(on_one_host(&mut rig, true), 0, "said once");
    assert_eq!(on_one_host(&mut rig, false), 0);
    assert_eq!(on_one_host(&mut rig, true), 1);
    assert_eq!(on_one_host(&mut rig, false), 0, "two again");

    let mut lobby = with_the_lane(false);
    assert_eq!(on_one_host(&mut lobby, true), 0, "not at its table");
}

#[test]
fn at_a_table_one_card_stands_at_a_time() {
    let mut rig = with_the_lane(true);
    ask(&mut rig, false);
    rig.app
        .world_mut()
        .resource_mut::<LobbyState>()
        .ranked_found = Some(uuid::Uuid::from_u128(1));
    rig.bob_says("psst");
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    let world = rig.app.world_mut();
    let mut lanes = world.query_filtered::<&Children, With<crate::notices::place::ToastLane>>();
    let lane = lanes.single(world).expect("one lane");
    assert_eq!(lane.len(), 1);
}
