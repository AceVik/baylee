//! The system's own keyboard for the chat's boxes, where the system does the
//! typing and serves no field that reads keys (`crate::softkeys`): a tap in a
//! box raises it, what it writes goes into the box, and the open window stands
//! on it instead of under it.

#[allow(clippy::wildcard_imports)] // the chat's own vocabulary
use super::*;
use crate::shellkit::InputClass;
use crate::softkeys::{Owner, SoftKey, SoftKeyboard};
use baylee_client_core::lobby::FieldKind;
use baylee_client_core::social::{ComposerKey, ComposerOutcome};
use baylee_client_core::textbuf::TextBuffer;

/// The longest text of a box that is not the composer.
pub(super) const SMALL_BOX: usize = 64;

/// The box the system's keyboard belongs to now.
///
/// Opening the chat puts the caret into its composer, and a keyboard over
/// half the glass is no answer to that: the composer waits for a finger in
/// it. Every other box is opened by asking to write in it.
fn wanted(ui: &ChatUi, input: InputClass) -> Option<Field> {
    (ui.typing
        && input == InputClass::Touch
        && ui.sheet.is_none()
        && !ui.vault_open
        && (ui.asked || ui.field != Field::Composer))
        .then_some(ui.field)
}

/// Raises, reads and lowers the keyboard.
pub(super) fn soft_keys(
    mut keys: ResMut<SoftKeyboard>,
    input: Option<Res<InputClass>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
) {
    if !SoftKeyboard::owns_typing() || SoftKeyboard::serves_keys() {
        return;
    }
    if ui.asked && !ui.typing {
        ui.asked = false;
    }
    let want = wanted(&ui, input.as_deref().copied().unwrap_or_default()).filter(|_| host.active());
    if want != ui.keyboard {
        ui.keyboard = want;
        // What the last box's keyboard still had to say is not this box's.
        keys.by(Owner::Chat).close();
        keys.discard();
        if want.is_some() {
            keys.by(Owner::Chat)
                .open(kind(ui.field), written(&host, &ui));
        }
        return;
    }
    if want.is_none() {
        return;
    }
    let mut keys = keys.by(Owner::Chat);
    if keys.returned() {
        keys.open(kind(ui.field), written(&host, &ui));
    }
    for key in keys.drain() {
        match take(&mut host, &mut ui, key) {
            After::Goes => {}
            After::Anew => keys.open(kind(ui.field), written(&host, &ui)),
            After::Lowers => keys.close(),
        }
    }
}

/// What the keyboard should know about a box.
fn kind(field: Field) -> FieldKind {
    match field {
        Field::Composer => FieldKind::Message,
        Field::Find | Field::History | Field::Entry => FieldKind::Name,
    }
}

/// What becomes of the keyboard after a key of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
    /// It goes on writing into the same text.
    Goes,
    /// The box holds another text than it: a line was sent.
    Anew,
    /// It goes down.
    Lowers,
}

fn take(host: &mut SocialHost, ui: &mut ChatUi, key: SoftKey) -> After {
    match key {
        SoftKey::Text {
            value,
            cursor,
            anchor,
        } => {
            if ui.field == Field::Composer {
                if let Some(machine) = host.machine.as_mut() {
                    machine.composer_mut().written(&value, cursor, anchor);
                }
            } else if let Some(buffer) = small(ui) {
                let short: String = value
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(SMALL_BOX)
                    .collect();
                buffer.set(&short, cursor, anchor);
            }
            After::Goes
        }
        SoftKey::Caret { cursor, anchor } => {
            if ui.field == Field::Composer {
                if let Some(machine) = host.machine.as_mut() {
                    machine.composer_mut().place(cursor, anchor);
                }
            } else if let Some(buffer) = small(ui) {
                buffer.place(cursor, anchor);
            }
            After::Goes
        }
        SoftKey::Submit if ui.field == Field::Composer => {
            if let Some(machine) = host.machine.as_mut() {
                let (outcome, effects) = machine.key(ComposerKey::Enter, now_ms(), &mut OsEntropy);
                host.carry_out(effects);
                if matches!(outcome, ComposerOutcome::Submit) {
                    ui.follow = true;
                }
            }
            After::Anew
        }
        SoftKey::Submit => {
            keys::answer_box(host, ui);
            After::Lowers
        }
        SoftKey::Dismiss => {
            ui.typing = false;
            ui.asked = false;
            After::Lowers
        }
    }
}

/// The text of the box that has the caret.
fn written<'a>(host: &'a SocialHost, ui: &'a ChatUi) -> &'a str {
    match ui.field {
        Field::Composer => host.machine().map_or("", |m| m.composer().text()),
        Field::Find => ui.find.text(),
        Field::History => ui.history_find.as_ref().map_or("", |b| b.text()),
        Field::Entry => ui.entry.as_ref().map_or("", |(_, b)| b.text()),
    }
}

/// The buffer of a box that is not the composer.
pub(super) fn small(ui: &mut ChatUi) -> Option<&mut TextBuffer> {
    match ui.field {
        Field::Composer => None,
        Field::Find => Some(&mut ui.find),
        Field::History => ui.history_find.as_mut(),
        Field::Entry => ui.entry.as_mut().map(|(_, buffer)| buffer),
    }
}

/// How much of the canvas the keyboard covers, in the canvas's units, while
/// it writes for the chat.
pub(super) fn covered(ui: &ChatUi, keys: Option<&SoftKeyboard>, pixels: f32) -> f32 {
    #[allow(clippy::cast_precision_loss)] // a screen's height
    keys.filter(|_| ui.keyboard.is_some()).map_or(0.0, |k| {
        k.covered_height() as f32 / pixels.max(f32::EPSILON)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_in_a_box_raises_the_keyboard_and_opening_the_chat_does_not() {
        let mut ui = ChatUi {
            typing: true,
            ..ChatUi::default()
        };
        assert_eq!(wanted(&ui, InputClass::Touch), None, "only opened");
        ui.asked = true;
        assert_eq!(wanted(&ui, InputClass::Touch), Some(Field::Composer));
        assert_eq!(wanted(&ui, InputClass::Pointer), None, "a real keyboard");
        ui.field = Field::Find;
        ui.asked = false;
        assert_eq!(wanted(&ui, InputClass::Touch), Some(Field::Find));
        ui.typing = false;
        assert_eq!(wanted(&ui, InputClass::Touch), None);
    }

    #[test]
    fn what_the_keyboard_writes_goes_into_the_box_with_the_caret() {
        let mut host = SocialHost::default();
        let mut ui = ChatUi {
            typing: true,
            field: Field::Find,
            ..ChatUi::default()
        };
        let long = "ä".repeat(SMALL_BOX + 9);
        let text = SoftKey::Text {
            cursor: long.len(),
            value: long,
            anchor: None,
        };
        assert_eq!(take(&mut host, &mut ui, text), After::Goes);
        assert_eq!(ui.find.text().chars().count(), SMALL_BOX);
        assert_eq!(ui.find.cursor(), ui.find.text().len());
        let back = SoftKey::Caret {
            cursor: 0,
            anchor: None,
        };
        assert_eq!(take(&mut host, &mut ui, back), After::Goes);
        assert_eq!(ui.find.cursor(), 0);
        assert_eq!(take(&mut host, &mut ui, SoftKey::Dismiss), After::Lowers);
        assert!(!ui.typing);
    }
}
