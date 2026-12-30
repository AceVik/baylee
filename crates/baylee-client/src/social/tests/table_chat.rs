//! The chat at a table being played: its button is all that stands there, and
//! opens the window over the table; what is said meanwhile comes up at the
//! button as a speech bubble.

use baylee_client_core::notices::{Kind, Level};
use baylee_client_core::social::{ChatTab, Intent, TabFilter};
use baylee_protocol::social::Conv;
use bevy::prelude::*;

use super::older::{FIRST, SECOND, hear, hear_in, rig, sit};
use super::pane::Rig;
use crate::hud::{MenuAction, MenuButton};
use crate::notices::{self, Notices, bubble::SpeechBubble};
use crate::settings::ClientSettings;
use crate::social::window::{ChatPress, Part};
use crate::social::{ChatUi, SocialHost, drawer};
use crate::ui_button::testing;
use crate::{ChatDoor, Duel, DuelPhase};

/// Seated at a table being played, in a window `width` wide.
pub(super) fn at_a_table(width: f32) -> Rig {
    let mut rig = rig();
    let world = rig.app.world_mut();
    world.insert_resource(ClientSettings::default());
    world.insert_resource(Duel::default());
    world
        .resource_mut::<NextState<DuelPhase>>()
        .set(DuelPhase::Playing);
    let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
    window.resolution.set(width, 720.0);
    sit(&mut rig, Some(FIRST));
    rig.frames(4);
    rig
}

fn ui(rig: &Rig) -> &ChatUi {
    rig.app.world().resource::<ChatUi>()
}

fn unread(rig: &Rig) -> u32 {
    rig.machine()
        .unread_where(&TabFilter::standard(ChatTab::All))
        .0
}

/// The words of the first line drawn.
fn said(rig: &mut Rig) -> String {
    let row = rig.rows()[0].0;
    let world = rig.app.world();
    let children = |e: Entity| {
        world
            .get::<Children>(e)
            .into_iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>()
    };
    children(row)
        .into_iter()
        .filter(|e| world.get::<Text>(*e).is_some())
        .flat_map(children)
        .filter_map(|e| world.get::<TextSpan>(e))
        .map(|span| span.0.as_str())
        .collect()
}

pub(super) fn press(rig: &mut Rig, wanted: &ChatPress) {
    let control = rig
        .app
        .world_mut()
        .query::<(Entity, &ChatPress)>()
        .iter(rig.app.world())
        .find_map(|(e, p)| (p == wanted).then_some(e))
        .unwrap_or_else(|| panic!("no control for {wanted:?}"));
    testing::click(&mut rig.app, control);
    rig.frames(3);
}

fn door(rig: &mut Rig) {
    rig.app.world_mut().resource_mut::<Duel>().chat_door = Some(ChatDoor::Chat);
    rig.frames(3);
}

#[test]
fn a_game_begins_with_nothing_but_the_button() {
    let mut rig = at_a_table(1280.0);
    assert!(!ui(&rig).open && !ui(&rig).shown());
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert_eq!(unread(&rig), 1, "counted at its button");

    door(&mut rig);
    assert!(ui(&rig).open && ui(&rig).typing);
    assert_eq!(ui(&rig).tab(), ChatTab::Table);
    assert!(said(&mut rig).ends_with("hello"));
    assert_eq!(unread(&rig), 0, "read once it stands");

    door(&mut rig);
    assert!(!ui(&rig).open && !ui(&rig).holds_keyboard());
    sit(&mut rig, Some(SECOND));
    rig.frames(3);
    assert!(!ui(&rig).open, "the next table opens nothing either");
    door(&mut rig);
    assert!(rig.rows().is_empty(), "and starts empty");
    press(&mut rig, &ChatPress::Close);
    assert!(!ui(&rig).open);
}

#[test]
fn the_button_leads_to_a_whisper_that_waits() {
    let mut rig = at_a_table(1280.0);
    rig.bob_says("psst");
    rig.frames(3);
    door(&mut rig);
    assert!(ui(&rig).open);
    assert_eq!(ui(&rig).tab(), ChatTab::Private);
    let composer = rig.part(Part::Composer);
    assert!(rig.app.world().get_entity(composer).is_ok());
}

/// The same with the notices, and the chat's button in the tray.
fn with_the_button() -> Rig {
    let mut rig = at_a_table(1280.0);
    notices::install(&mut rig.app);
    // What a press asks for, the drawer's system carries out.
    rig.app.add_systems(Update, drawer::asks);
    rig.app.world_mut().spawn((
        MenuButton {
            action: MenuAction::ToggleChat,
        },
        Node::default(),
        ComputedNode {
            size: Vec2::splat(26.0),
            inverse_scale_factor: 1.0,
            ..ComputedNode::default()
        },
        bevy::ui::UiGlobalTransform::from_xy(1180.0, 600.0),
    ));
    rig.frames(2);
    rig
}

/// The bubble, with all its words.
fn bubble(rig: &mut Rig) -> Option<(Entity, String)> {
    let world = rig.app.world_mut();
    let root = world
        .query_filtered::<Entity, With<SpeechBubble>>()
        .iter(world)
        .next()?;
    let mut said = String::new();
    let mut walk = vec![root];
    while let Some(at) = walk.pop() {
        // The sender's monogram belongs to the portrait, not the sentence.
        if world.get::<crate::shellkit::avatar::Avatar>(at).is_some() {
            continue;
        }
        if let Some(text) = world.get::<Text>(at) {
            said.push_str(&text.0);
        }
        if let Some(span) = world.get::<TextSpan>(at) {
            said.push_str(&span.0);
        }
        if let Some(children) = world.get::<Children>(at) {
            walk.extend(children.iter().rev());
        }
    }
    Some((root, said))
}

/// Who and what, the newest first in line and the rest as a number; no second
/// notice of it; gone after its time, with the count left at the button.
#[test]
fn what_is_said_while_it_is_shut_comes_up_at_the_button() {
    let mut rig = with_the_button();
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert_eq!(bubble(&mut rig).unwrap().1, "Bob: hello");
    hear(&mut rig, FIRST, "are you there?");
    hear(&mut rig, FIRST, "your turn");
    rig.frames(3);
    assert_eq!(bubble(&mut rig).unwrap().1, "Bob: your turn+2");
    assert!(rig.app.world().resource::<Notices>().lane.is_empty());

    rig.frames(60 * 6);
    assert!(bubble(&mut rig).is_none(), "gone after its time");
    assert_eq!(unread(&rig), 3);

    hear(&mut rig, FIRST, "hello?");
    rig.frames(3);
    let (at, said) = bubble(&mut rig).unwrap();
    assert_eq!(said, "Bob: hello?", "counted from the start again");
    testing::click(&mut rig.app, at);
    rig.frames(3);
    assert!(ui(&rig).open && ui(&rig).tab() == ChatTab::Table);
    assert_eq!(unread(&rig), 0, "read, and the button counts none");
    assert!(bubble(&mut rig).is_none());
    hear(&mut rig, FIRST, "there you are");
    rig.frames(3);
    assert!(bubble(&mut rig).is_none(), "the window says it itself");
}

/// It hung over a button of the game, and a press on both went to either: the
/// game's deed was not done, or the chat stayed shut.
#[test]
fn a_button_of_the_game_under_it_keeps_its_click_for_itself() {
    #[derive(Component, Clone, PartialEq)]
    struct Pass;
    #[derive(Resource, Default)]
    struct Passed(usize);
    let mut rig = with_the_button();
    let read = |mut clicks: crate::ui_button::Clicks<Pass>, mut passed: ResMut<Passed>| {
        passed.0 += clicks.read().len();
    };
    rig.app.init_resource::<Passed>().add_systems(Update, read);
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    // Which of two is told of a press first is up to their numbers: several.
    for done in 1..=8 {
        let world = rig.app.world_mut();
        let button = (crate::ui_button::UiButton, Node::default(), Pass);
        let button = world.spawn(button).id();
        let word = world.spawn((Node::default(), ChildOf(button))).id();
        let (at, _) = bubble(&mut rig).unwrap();
        testing::click_over(&mut rig.app, &[at, word]);
        rig.frames(1);
        assert!(!ui(&rig).open, "the button has it");
        let passed = rig.app.world().resource::<Passed>().0;
        assert_eq!(passed, done, "and does its deed");
    }
    let (at, _) = bubble(&mut rig).expect("and what was said still stands");
    testing::click(&mut rig.app, at);
    rig.frames(3);
    assert!(ui(&rig).open, "beside the button it opens the chat");
}

#[test]
fn a_table_chat_switched_off_only_counts() {
    let mut rig = with_the_button();
    {
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        let mut prefs = host.machine().unwrap().prefs().clone();
        prefs.notices.set(Kind::TableChat, Level::Off);
        host.act(Intent::SetPrefs(prefs));
    }
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert!(bubble(&mut rig).is_none());
    assert_eq!(unread(&rig), 1);
}

/// The table's lines and the team's come up at one button, and an answer goes where
/// the line came from.
#[test]
fn a_line_to_the_team_says_so() {
    let mut rig = with_the_button();
    let team = Conv::Team {
        game: FIRST.into(),
        team: 0,
    };
    hear_in(&mut rig, &team, "keep your blockers");
    rig.frames(3);
    assert_eq!(bubble(&mut rig).unwrap().1, "TeamBob: keep your blockers");
    {
        let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
        let mut prefs = host.machine().unwrap().prefs().clone();
        prefs.toast_text = false;
        host.act(Intent::SetPrefs(prefs));
    }
    hear_in(&mut rig, &team, "attack left");
    rig.frames(3);
    assert_eq!(
        bubble(&mut rig).unwrap().1,
        "TeamBob#0012 wrote to your team+1"
    );
    hear(&mut rig, FIRST, "your turn");
    rig.frames(3);
    assert_eq!(
        bubble(&mut rig).unwrap().1,
        "Bob#0012 wrote at your table+2"
    );
}
