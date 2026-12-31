use super::*;
use baylee_client_core::textbuf::{Dir, Step};
use bevy::input::keyboard::Key;
use bevy::prelude::{Rect, Vec2};

/// A phone: the system's editor, a field of the game and the relay between.
/// The editor is seen a frame late, as on the system's own thread.
struct Phone {
    relay: Relay,
    editor: TextBuffer,
    /// The editor is open, and the keyboard over the game.
    up: bool,
    write: Option<(TextBuffer, TextBuffer)>,
    seen: Option<(TextBuffer, bool)>,
    field: TextBuffer,
    place: Option<Place>,
    kind: FieldKind,
    /// What the field sent off with Enter, unless it has lines.
    sent: Vec<String>,
    /// The longest text the field takes.
    most: usize,
    /// How often the editor was written to.
    writes: usize,
}

const FIELD: (f64, f64) = (100.0, 300.0);

impl Phone {
    fn new(place: Place, kind: FieldKind) -> Self {
        let mut relay = Relay::default();
        let at = Rect::from_center_size(Vec2::new(100.0, 300.0), Vec2::new(180.0, 40.0));
        relay.fields.are(vec![at], None);
        Self {
            relay,
            editor: TextBuffer::new(""),
            up: false,
            write: None,
            seen: None,
            field: TextBuffer::new(""),
            place: Some(place),
            kind,
            sent: Vec::new(),
            most: usize::MAX,
            writes: 0,
        }
    }

    fn tap(&mut self, (x, y): (f64, f64), rested: f64) {
        self.relay.fields.pressed(x, y, 0.0);
        self.relay.tapped(x, y, rested, self.up);
    }

    /// What the soft keyboard does, at any moment between two frames.
    fn types(&mut self, text: &str) {
        assert!(self.up, "no keyboard to type {text:?} on");
        self.editor.replace_selection(text);
    }

    fn frame(&mut self) {
        // `Inner::look`: the last look's result, and the next look.
        if let Some((seen, wrote)) = self.seen.take() {
            self.relay.sees(seen, wrote);
        }
        let wrote = (self.write.take()).is_some_and(|(seen, wants)| {
            let still = seen.text() == self.editor.text();
            if still {
                self.editor = wants;
                self.writes += 1;
            }
            still
        });
        if self.up {
            self.seen = Some((self.editor.clone(), wrote));
        }
        let (keys, paste) = self.relay.keys(Entity::PLACEHOLDER);
        for key in keys.iter().filter(|key| key.state.is_pressed()) {
            self.press(&key.logical_key, paste.as_deref());
        }
        let served = self.place.map(|place| Served {
            place,
            kind: self.kind,
            text: self.field.text().to_owned(),
            cursor: self.field.cursor(),
            anchor: None,
        });
        for order in self.relay.settle(served.as_ref(), false) {
            match order {
                Order::Open(_, holds) => {
                    (self.editor, self.up) = (holds, true);
                    (self.seen, self.write) = (None, None);
                }
                Order::Write { seen, wants } => self.write = Some((seen, wants)),
                Order::Paste => self.editor.replace_selection("from\nelsewhere"),
                Order::Close => (self.up, self.seen) = (false, None),
            }
        }
    }

    /// The field, which answers keys as the chat and the report form do.
    fn press(&mut self, key: &Key, paste: Option<&str>) {
        let lines = self.kind == FieldKind::Prose;
        match key {
            Key::Backspace => self.field.delete_back(),
            Key::ArrowLeft => self.field.move_caret(Step::Char, Dir::Left, false),
            Key::ArrowRight => self.field.move_caret(Step::Char, Dir::Right, false),
            Key::Enter if lines => self.field.replace_selection("\n"),
            Key::Enter => {
                self.sent.push(self.field.text().to_owned());
                self.field.clear();
            }
            Key::Control => {}
            Key::Character(text) => {
                let text = paste.unwrap_or(text);
                let room = self.most.saturating_sub(self.field.text().chars().count());
                let text: String = text.chars().take(room).collect();
                self.field.replace_selection(&text);
            }
            other => panic!("no field of this test knows {other:?}"),
        }
    }

    fn frames(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame();
        }
    }

    fn agree(&self, text: &str) {
        assert_eq!(self.field.text(), text, "the field");
        assert_eq!(self.editor.text(), text, "the editor");
        assert_eq!(self.editor.cursor(), self.field.cursor(), "the caret");
    }
}

fn chat() -> Phone {
    let mut phone = Phone::new(Place::Chat, FieldKind::Message);
    phone.frames(3);
    phone.tap(FIELD, 80.0);
    phone.frame();
    phone
}

#[test]
fn a_tap_raises_the_keyboard_and_a_caret_that_came_by_itself_does_not() {
    let mut phone = Phone::new(Place::Chat, FieldKind::Message);
    phone.frames(40);
    assert!(!phone.up, "opening the chat is no wish to write");
    phone.tap(FIELD, 80.0);
    phone.frame();
    assert!(phone.up);

    // A field that gets the caret a few frames after the tap.
    let mut phone = Phone::new(Place::Report, FieldKind::Prose);
    phone.place = None;
    phone.tap(FIELD, 80.0);
    phone.frames(5);
    phone.place = Some(Place::Report);
    phone.frame();
    assert!(phone.up);
}

#[test]
fn whatever_the_keyboard_does_the_field_holds_the_same() {
    let mut phone = chat();
    for text in ["H", "e", "llo", " ", "wörld", " 👍🏽", " かな"] {
        phone.types(text);
        phone.frame();
    }
    phone.frames(4);
    phone.agree("Hello wörld 👍🏽 かな");
    // A correction of a word in the middle, and a composed one at the end.
    phone.editor.set("Hallo wörld 👍🏽 漢字", 0, None);
    let end = phone.editor.text().len();
    phone.editor.place(end, None);
    phone.frames(6);
    phone.agree("Hallo wörld 👍🏽 漢字");
    assert_eq!(phone.writes, 0, "nothing is written over a composition");
}

#[test]
fn enter_sends_a_message_and_leaves_an_empty_editor() {
    let mut phone = chat();
    phone.types("gg");
    phone.frame();
    // The last letter and Enter between the same two looks, and typing on.
    phone.types("!\n");
    phone.frame();
    phone.types("w");
    phone.frames(8);
    assert_eq!(phone.sent, ["gg!"]);
    phone.agree("w");
    assert!(phone.up, "one writes on in a chat");
}

#[test]
fn enter_breaks_a_line_of_prose() {
    let mut phone = Phone::new(Place::Report, FieldKind::Prose);
    phone.tap(FIELD, 80.0);
    phone.frame();
    phone.types("one");
    phone.frame();
    phone.types("\n");
    phone.frame();
    phone.types("two");
    phone.frames(6);
    phone.agree("one\ntwo");
}

#[test]
fn a_paste_with_lines_sends_nothing() {
    let mut phone = chat();
    phone.tap(FIELD, 700.0);
    phone.frames(8);
    phone.agree("from\nelsewhere");
    // From the keyboard's own clipboard, its last line ended.
    phone.types(" and more\n");
    phone.frames(8);
    phone.agree("from\nelsewhere and more\n");
    assert!(phone.sent.is_empty());
}

#[test]
fn what_the_field_makes_of_the_text_is_written_back() {
    let mut phone = chat();
    phone.most = 5;
    phone.types("seven letters");
    phone.frames(6);
    phone.agree("seven");
    // The game takes a suggestion, and the caret is put elsewhere by a tap.
    phone.most = usize::MAX;
    phone.field.set("@Aminatou ", 10, None);
    phone.frames(6);
    phone.agree("@Aminatou ");
    phone.field.place(3, None);
    phone.frames(6);
    phone.types("x");
    phone.frames(6);
    phone.agree("@Amxinatou ");
}

/// The write is on its way when another letter comes.
#[test]
fn nothing_typed_is_lost_to_what_is_written_back() {
    for late in 0..8 {
        let mut phone = chat();
        phone.types("abc");
        phone.frames(4);
        // A real keyboard's Backspace reaches the field and not the editor.
        phone.field.delete_back();
        phone.frames(late);
        phone.types("d");
        phone.frames(10);
        phone.agree("abd");
    }
}

#[test]
fn back_leaves_the_caret_and_a_tap_brings_the_keyboard_again() {
    let mut phone = chat();
    phone.types("ab");
    phone.frame();
    phone.types("c");
    phone.frame();
    // The system says that the keyboard has gone, with the last letter.
    let (seen, _) = phone.seen.take().unwrap();
    phone.relay.sees(seen, false);
    phone.relay.rests();
    phone.up = false;
    phone.frames(5);
    assert_eq!(phone.field.text(), "abc", "the last letter came");
    assert!(!phone.up);
    phone.tap(FIELD, 80.0);
    phone.frame();
    assert!(phone.up);
    phone.agree("abc");
}

#[test]
fn a_field_that_goes_takes_the_keyboard_along() {
    let mut phone = chat();
    phone.place = None;
    phone.frames(2);
    assert!(phone.up, "its form is drawn anew");
    phone.place = Some(Place::Chat);
    phone.frame();
    phone.place = None;
    phone.frames(6);
    assert!(!phone.up);
    // Another field comes up by itself, over the first.
    let mut phone = chat();
    phone.frames(40);
    phone.place = Some(Place::Report);
    phone.frame();
    assert!(!phone.up);
}

#[test]
fn enter_leads_on_to_another_field_with_the_keyboard_up() {
    let mut phone = Phone::new(Place::ChatEntry, FieldKind::Name);
    phone.tap(FIELD, 80.0);
    phone.frame();
    phone.types("Aminatou\n");
    // More than fingers type at once comes from a clipboard, here without lines.
    phone.frames(8);
    assert!(phone.sent.is_empty());
    phone.types("\n");
    phone.frames(2);
    assert_eq!(phone.sent.len(), 1);
    phone.place = Some(Place::Chat);
    phone.frame();
    assert!(phone.up);
    phone.agree("");
}

#[test]
fn a_box_that_a_tap_opens_to_be_written_in_brings_the_keyboard() {
    let button = (100.0, 700.0);
    for (place, comes) in [(Place::ChatEntry, true), (Place::Chat, false)] {
        let mut phone = Phone::new(place, FieldKind::Name);
        phone.place = None;
        phone.tap(button, 80.0);
        phone.frames(4);
        assert!(!phone.up, "nothing is open yet");
        phone.place = Some(place);
        phone.frames(2);
        assert_eq!(phone.up, comes, "{place:?}");
    }
    // Long after the finger it opened by itself.
    let mut phone = Phone::new(Place::ChatEntry, FieldKind::Name);
    phone.place = None;
    phone.tap(button, 80.0);
    phone.frames(usize::from(ANSWER) + 1);
    phone.place = Some(Place::ChatEntry);
    phone.frames(2);
    assert!(!phone.up);
}

#[test]
fn a_box_that_a_button_opens_stands_above_the_keyboard() {
    // A phone on its side, of which a keyboard leaves 189 points.
    const HEIGHT: f32 = 484.0;
    const COVERED: f32 = 295.0;
    let whole = Rect::new(720.0, 60.0, 1040.0, 100.0);
    let boxed = Rect::new(720.0, 219.0, 900.0, 259.0);
    let mut phone = Phone::new(Place::ChatEntry, FieldKind::Name);
    phone.relay.height = HEIGHT;
    phone.relay.fields.are(vec![whole], None);
    phone.place = None;
    phone.tap((1000.0, 80.0), 80.0);
    phone.place = Some(Place::ChatEntry);
    phone.frames(2);
    assert!(phone.up);
    // The drawer lays its box out a frame later than it says that it has it.
    phone.relay.stand(vec![whole], None, COVERED);
    phone.relay.stand(vec![whole, boxed], Some(boxed), COVERED);
    let foot = f64::from(boxed.max.y) - phone.relay.lift;
    assert!(foot <= f64::from(HEIGHT - COVERED), "its foot is at {foot}");
    // The chat's message stands on the keyboard by itself, and no other field
    // that has a caret of its own moves the view for it.
    phone.place = Some(Place::Chat);
    phone.tap((800.0, 80.0), 80.0);
    phone.frames(2);
    phone.relay.stand(vec![whole, boxed], Some(boxed), COVERED);
    assert_eq!(phone.relay.lift, 0.0);
}

#[test]
fn the_keyboard_goes_when_the_finger_does() {
    let mut phone = chat();
    phone.tap(FIELD, 80.0);
    phone.frames(2);
    assert!(phone.up);
    // A press beside the chat takes the caret out of it at once.
    phone.relay.fields.pressed(100.0, 700.0, 0.0);
    phone.place = None;
    phone.frames(20);
    assert!(phone.up, "the chat would grow under the finger");
    phone.relay.tapped(100.0, 700.0, 80.0, phone.up);
    phone.frames(6);
    assert!(!phone.up);
}

#[test]
fn a_finger_beside_everything_is_told_and_one_that_slid_is_not() {
    let mut phone = chat();
    phone.tap((400.0, 40.0), 80.0);
    assert_eq!(phone.relay.fields.beside(), Some(Vec2::new(400.0, 40.0)));
    phone.relay.fields.pressed(400.0, 40.0, 0.0);
    phone.relay.tapped(400.0, 90.0, 80.0, true);
    assert_eq!(phone.relay.fields.beside(), None);
    phone.up = false;
    phone.tap((400.0, 40.0), 80.0);
    assert_eq!(phone.relay.fields.beside(), None, "nothing to put away");
}

#[test]
fn an_owner_loses_the_editor_to_a_field_over_it() {
    let served = Served {
        place: Place::Report,
        kind: FieldKind::Prose,
        text: String::new(),
        cursor: 0,
        anchor: None,
    };
    // By a tap: the editor stays and the keyboard with it.
    let mut relay = Relay::default();
    let at = Rect::from_center_size(Vec2::new(100.0, 300.0), Vec2::new(180.0, 40.0));
    relay.fields.are(vec![at], None);
    relay.fields.pressed(100.0, 300.0, 0.0);
    relay.tapped(100.0, 300.0, 80.0, true);
    relay.yields();
    let orders = relay.settle(Some(&served), false);
    assert!(matches!(orders[..], [Order::Open(FieldKind::Prose, _)]));
    // By itself: it goes.
    let mut relay = Relay::default();
    relay.yields();
    let orders = relay.settle(Some(&served), false);
    assert!(matches!(orders[..], [Order::Close]));
}

#[test]
fn a_break_among_few_letters_is_enter_and_in_more_a_paste() {
    let enter = Unit::enter;
    let words = |text| Unit::text(text, true);
    assert_eq!(typed("\n", true), [enter()]);
    assert_eq!(typed("ok\n", true), [words("ok"), enter()]);
    assert_eq!(typed("\na", true), [enter(), words("a")]);
    assert_eq!(typed("one\n", true), [Unit::pasted("one\n", true)]);
}
