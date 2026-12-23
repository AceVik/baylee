//! The chat at the foot of the table: folded until the player takes it out,
//! and then on the table's tab at every table. It takes no key and no place
//! the hand needs.

use baylee_client_core::social::{ChatTab, TabFilter};
use bevy::prelude::*;

use super::older::{FIRST, SECOND, hear, rig, sit};
use super::pane::Rig;
use crate::settings::{ClientSettings, TableChat};
use crate::social::window::{ChatPress, Part};
use crate::social::{ChatUi, SocialHost};
use crate::ui_button::testing;
use crate::{ChatDoor, Duel, DuelPhase};

/// Seated at a table being played, in a window `width` wide, with the chat
/// taken out at a table before.
pub(super) fn at_a_table(width: f32) -> Rig {
    let mut rig = rig();
    let world = rig.app.world_mut();
    world.insert_resource(ClientSettings {
        table_chat: TableChat::Open,
        ..ClientSettings::default()
    });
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

fn taken(rig: &Rig) -> f32 {
    rig.app.world().resource::<Duel>().chat_dock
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

fn press(rig: &mut Rig, wanted: &ChatPress) {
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
fn once_taken_out_the_chat_stands_at_the_foot_and_the_keys_stay_the_games() {
    let mut rig = at_a_table(1280.0);
    assert!(ui(&rig).docked && !ui(&rig).open);
    assert_eq!(ui(&rig).tab, ChatTab::Table);
    assert!(!ui(&rig).holds_keyboard(), "nobody asked to write");
    assert!(taken(&rig) > 0.0, "the hand is told");
    let root = rig.root();
    assert_eq!(
        *rig.app.world().get::<GlobalZIndex>(root).unwrap(),
        GlobalZIndex(0),
        "under everything the game puts in front of the hand"
    );

    // In front of the player: what is said there is read.
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert_eq!(rig.rows().len(), 1);
    assert_eq!(unread(&rig), 0);
    // Room for the words: no time, and no account tag behind the name.
    assert_eq!(said(&mut rig), "Bob: hello");
    assert!(
        rig.app.world().resource::<SocialHost>().toasts.is_empty(),
        "no second copy over the board"
    );

    press(&mut rig, &ChatPress::Field);
    assert!(ui(&rig).typing, "a press into the field is asking");
}

/// Before anybody took it out only its button is there, with what waits
/// unread; a press on it takes the chat out, and that is kept.
#[test]
fn a_first_table_has_its_chat_folded_and_counts_what_is_said() {
    let mut rig = at_a_table(1280.0);
    rig.app.insert_resource(ClientSettings::default());
    rig.frames(3);
    assert!(!ui(&rig).docked && !ui(&rig).open);
    assert!(taken(&rig) <= 0.0, "the hand has its whole bar");
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    assert_eq!(unread(&rig), 1, "counted on its button");
    door(&mut rig);
    assert!(ui(&rig).docked && !ui(&rig).open);
    assert_eq!(unread(&rig), 0, "and read once it stands");
    let kept = serde_json::to_string(rig.app.world().resource::<ClientSettings>()).unwrap();
    let kept: ClientSettings = serde_json::from_str(&kept).unwrap();
    assert!(kept.table_chat.is_open(), "also after the next start");
}

/// The dock lies under everything the client puts over the table. What is
/// said meanwhile waits, and is read once the player is back at it.
#[test]
fn what_is_said_under_the_settings_is_not_read() {
    use crate::outside::OuterKeys;
    let mut rig = at_a_table(1280.0);
    for over in [
        OuterKeys {
            settings_over_table: true,
            ..OuterKeys::default()
        },
        OuterKeys {
            report: true,
            ..OuterKeys::default()
        },
    ] {
        rig.app.insert_resource(over);
        rig.frames(2);
        hear(&mut rig, FIRST, "are you there?");
        rig.frames(3);
        assert_eq!(unread(&rig), 1, "{over:?}");
        rig.app.insert_resource(OuterKeys::default());
        rig.frames(3);
        assert_eq!(unread(&rig), 0);
    }
}

#[test]
fn folded_away_it_stays_folded_at_the_next_table() {
    let mut rig = at_a_table(1280.0);
    press(&mut rig, &ChatPress::Fold);
    let folded = |rig: &Rig| {
        !rig.app
            .world()
            .resource::<ClientSettings>()
            .table_chat
            .is_open()
    };
    assert!(folded(&rig) && !ui(&rig).docked);
    assert!(taken(&rig) <= 0.0, "the hand has its bar back");
    sit(&mut rig, Some(SECOND));
    rig.frames(3);
    assert!(!ui(&rig).docked && !ui(&rig).open);
    door(&mut rig);
    assert!(!folded(&rig) && ui(&rig).docked, "its button takes it out");
    door(&mut rig);
    assert!(folded(&rig) && !ui(&rig).docked, "and folds it again");
}

#[test]
fn the_large_window_takes_its_place_and_gives_it_back() {
    let mut rig = at_a_table(1280.0);
    press(&mut rig, &ChatPress::Larger);
    assert!(ui(&rig).open && !ui(&rig).docked);
    assert_eq!(ui(&rig).tab, ChatTab::Table);
    press(&mut rig, &ChatPress::Tab(ChatTab::Private));
    press(&mut rig, &ChatPress::Close);
    assert!(ui(&rig).docked && !ui(&rig).open);
    assert_eq!(ui(&rig).tab, ChatTab::Table, "the table's own tab again");
    assert!(
        rig.app
            .world()
            .resource::<ClientSettings>()
            .table_chat
            .is_open(),
        "shutting the window is not folding the chat"
    );
}

/// The tab stays the same, what it shows does not: what is said at the next
/// table is in front of the player as well.
#[test]
fn the_next_table_is_read_as_the_first_was() {
    let mut rig = at_a_table(1280.0);
    hear(&mut rig, FIRST, "hello");
    rig.frames(3);
    sit(&mut rig, Some(SECOND));
    rig.frames(3);
    assert!(rig.rows().is_empty(), "a new table starts empty");
    hear(&mut rig, SECOND, "again");
    rig.frames(3);
    assert_eq!(said(&mut rig), "Bob: again");
    assert_eq!(unread(&rig), 0);
    // And after the large window was open in its place.
    press(&mut rig, &ChatPress::Larger);
    press(&mut rig, &ChatPress::Close);
    hear(&mut rig, SECOND, "once more");
    rig.frames(3);
    assert_eq!(unread(&rig), 0);
}

#[test]
fn where_the_hand_needs_the_room_or_nobody_can_answer_it_does_not_stand() {
    let mut rig = at_a_table(900.0);
    assert!(!ui(&rig).docked, "no room beside a hand of seven");
    assert!(taken(&rig) <= 0.0);
    door(&mut rig);
    assert!(ui(&rig).open, "its button opens the window instead");

    let mut rig = at_a_table(1280.0);
    sit(&mut rig, None);
    rig.frames(3);
    assert!(!ui(&rig).docked, "a game without a table has no chat");

    let mut rig = at_a_table(1280.0);
    rig.app.world_mut().resource_mut::<Duel>().watching = true;
    rig.frames(3);
    assert!(!ui(&rig).docked, "who watches is no member of the table");
}

#[test]
fn the_button_leads_to_a_whisper_before_it_folds_the_table() {
    let mut rig = at_a_table(1280.0);
    rig.bob_says("psst");
    rig.frames(3);
    assert_eq!(
        rig.machine()
            .unread_where(&TabFilter::standard(ChatTab::Private))
            .0,
        1
    );
    door(&mut rig);
    assert!(ui(&rig).open);
    assert_eq!(ui(&rig).tab, ChatTab::Private);
    let composer = rig.part(Part::Composer);
    assert!(rig.app.world().get_entity(composer).is_ok());
}
