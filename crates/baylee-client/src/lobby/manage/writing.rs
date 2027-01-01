//! What is written under a question: an editor of its own for each line, with a
//! caret, a selection and the way back. What they hold goes to the question
//! with every key, and is gone with it.

use super::{Act, Action, Field, Page, stops};
use crate::shellkit::controls::{Disabled, Kit};
use crate::shellkit::entry::{self, Editing};
use crate::shellkit::focus::{Activated, OwnEditor, ShellField, Stop};
use crate::shellkit::{px_fixed, tokens};
use crate::softkeys::{Place, SoftKeyboard};
use baylee_client_core::lobby::FieldKind;
use baylee_client_core::manage::desk::orders::{Asked, Asks, Intent, Said};
use baylee_client_core::textbuf::TextBuffer;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;

/// One that is typed.
#[derive(Default)]
struct Line {
    text: TextBuffer,
    edits: Editing,
    most: usize,
    long: bool,
    secret: bool,
    /// How often the question filled it itself.
    set: u32,
}

/// The editors of the question that stands.
#[derive(Resource, Default)]
pub(super) struct Writing {
    of: Option<Intent>,
    /// None where a line is chosen.
    lines: Vec<Option<Line>>,
    /// Which one has the caret.
    at: Option<usize>,
    nothing: TextBuffer,
}

impl entry::Source for Writing {
    fn buffer(&self) -> &TextBuffer {
        &self.nothing
    }

    fn focused(&self) -> bool {
        false
    }

    fn frozen(&self) -> bool {
        self.of.is_none()
    }

    fn place(&mut self, _: usize, _: Option<usize>) {}

    fn nth(&self, at: usize) -> Option<&TextBuffer> {
        self.line(at).map(|line| &line.text)
    }

    fn focused_nth(&self, at: usize) -> bool {
        self.at == Some(at)
    }

    fn place_nth(&mut self, at: usize, cursor: usize, anchor: Option<usize>) {
        if let Some(line) = self.lines.get_mut(at).and_then(Option::as_mut) {
            line.edits.cancel();
            line.text.place(cursor, anchor);
        }
    }
}

impl Writing {
    fn line(&self, at: usize) -> Option<&Line> {
        self.lines.get(at)?.as_ref()
    }

    /// The text of a line.
    pub(super) fn text(&self, at: usize) -> &str {
        self.line(at).map_or("", |line| line.text.text())
    }

    /// What goes with the answer: a form has it already.
    pub(super) fn reason(&self, asked: &Asked) -> &str {
        if asked.is_form() { "" } else { self.text(0) }
    }

    /// Forgets everything that was written.
    pub(super) fn clear(&mut self) {
        if self.of.is_some() {
            *self = Self::default();
        }
    }

    /// Keeps to the question: other editors for another one, and what it
    /// filled in itself.
    pub(super) fn follow(&mut self, asked: &Asked, said: &Said) {
        if self.of.as_ref() != Some(&asked.intent) {
            self.at = None;
            self.lines = if asked.is_form() {
                said.lines
                    .iter()
                    .enumerate()
                    .map(|(at, line)| match line.asks {
                        Asks::Written {
                            most, long, secret, ..
                        } => Some(Line::new(asked.text(at), most, long, secret)),
                        Asks::Chosen { .. } => None,
                    })
                    .collect()
            } else if said.typed.is_some() {
                vec![Some(Line::new("", asked.most(), asked.long(), false))]
            } else {
                Vec::new()
            };
            self.of = Some(asked.intent.clone());
        }
        for (at, (line, said)) in self.lines.iter_mut().zip(&said.lines).enumerate() {
            if let (Some(line), Asks::Written { set, .. }) = (line, &said.asks)
                && line.set != *set
            {
                line.set = *set;
                line.edits.edit(&mut line.text, |text| {
                    let now = asked.text(at);
                    text.set(now, now.len(), None);
                });
            }
        }
    }

    /// Hands a line to the form it stands in.
    fn tell(&self, at: usize, page: &mut Page) {
        if page.desk.asked().is_some_and(Asked::is_form) {
            page.desk.write(at, self.text(at));
        }
    }

    /// Writes as somebody at the keyboard does, within what the line takes.
    #[cfg(test)]
    pub(super) fn fill(&mut self, at: usize, text: &str, page: &mut Page) {
        if let Some(line) = self.lines.get_mut(at).and_then(Option::as_mut) {
            let most = line.most;
            line.edits.edit(&mut line.text, |into| {
                into.select_all();
                entry::insert(into, text, most);
            });
        }
        self.tell(at, page);
    }
}

impl Line {
    fn new(text: &str, most: usize, long: bool, secret: bool) -> Self {
        Self {
            text: TextBuffer::new(text),
            edits: if secret {
                Editing::of_a_secret()
            } else if long {
                Editing::of_lines()
            } else {
                Editing::default()
            },
            most,
            long,
            secret,
            set: 0,
        }
    }
}

/// How many lines of text a field shows before it scrolls.
fn height(kit: Kit, most: usize) -> f32 {
    let lines = match most {
        2_000.. => 8.0,
        400.. => 5.0,
        _ => 3.0,
    };
    if kit.m.low {
        f32::min(lines, 3.0)
    } else {
        lines
    }
}

/// The field of a line.
pub(super) fn field(
    commands: &mut Commands,
    kit: Kit,
    at: usize,
    text: &str,
    (most, long, secret): (usize, bool, bool),
) -> Entity {
    let font = crate::hud::tf(
        kit.fonts,
        crate::shellkit::surfaces::whole_pixels(kit.m.text),
    );
    let look = kit.look();
    let (pad, tall) = if long {
        let line = kit.m.text * 1.2;
        (
            px_fixed(8.0),
            px_fixed(line.mul_add(height(kit, most), 18.0)),
        )
    } else {
        (px_fixed(0.0), px_fixed(kit.m.field))
    };
    let view = entry::view_nth::<Writing>(
        commands,
        font,
        entry::Said {
            text: if secret { "" } else { text },
            hint: "",
            ink: look.ink,
            muted: look.muted,
        },
        entry::Shape {
            at,
            wrap: long,
            veiled: secret,
        },
        Node {
            width: percent(100),
            height: tall,
            flex_shrink: 0.0,
            padding: UiRect::axes(px_fixed(kit.m.field_pad), pad),
            border: UiRect::all(px_fixed(1.0)),
            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
            ..default()
        },
    );
    commands.entity(view).insert((
        Field::Line(u8::try_from(at).unwrap_or(u8::MAX)),
        ShellField::new("", ""),
        OwnEditor,
        Stop::new(stops::QUESTION.name, stops::line(at)),
        BackgroundColor(look.control),
        BorderColor::all(look.border),
        crate::shellkit::surfaces::elevation_subcard(),
    ));
    view
}

/// What the keys do to the line with the caret. Enter in a line of its own goes
/// on to the answer, which a second one gives; with the command key it gives it
/// at once.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn keys(
    mut page: ResMut<Page>,
    mut writing: ResMut<Writing>,
    mut typed: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut focus: ResMut<InputFocus>,
    mut ring: ResMut<InputFocusVisible>,
    fields: Query<&Field>,
    answers: Query<(Entity, &Stop, &Action), Without<Disabled>>,
    lines: entry::Lines<Writing>,
    soft: Option<ResMut<SoftKeyboard>>,
    mut out: MessageWriter<Activated>,
) {
    let at = focus
        .get()
        .filter(|_| page.open && page.preview.is_none())
        .and_then(|entity| fields.get(entity).ok())
        .and_then(|field| match field {
            Field::Line(at) => Some(usize::from(*at)),
            _ => None,
        })
        .filter(|at| writing.line(*at).is_some())
        .filter(|_| page.desk.asked().is_some_and(|asked| !asked.sent));
    if writing.at != at {
        if let Some(line) = writing
            .at
            .and_then(|was| writing.lines.get_mut(was)?.as_mut())
        {
            line.edits.cancel();
        }
        writing.at = at;
    }
    let (Some(at), Some(codes)) = (at, codes) else {
        typed.clear();
        return;
    };
    let before = writing.line(at).map(|line| line.text.revision());
    if let Some(line) = writing
        .bypass_change_detection()
        .lines
        .get_mut(at)
        .and_then(Option::as_mut)
        && line.edits.pending()
    {
        line.edits.poll(&mut line.text, line.most);
    }
    let command = crate::shellkit::keys::command_held(&codes);
    for key in typed.read().filter(|key| key.state.is_pressed()) {
        let long = writing.line(at).is_some_and(|line| line.long);
        match key.logical_key {
            Key::Escape | Key::Tab => continue,
            Key::Enter if command || !long => {
                let go = answers
                    .iter()
                    .find(|(.., action)| **action == Action::Do(Act::Go));
                if let Some((entity, stop, _)) = go.filter(|_| !key.repeat) {
                    if command {
                        out.write(Activated {
                            entity,
                            stop: *stop,
                            by_key: true,
                        });
                    } else {
                        focus.set(entity, FocusCause::Navigated);
                        ring.0 = true;
                    }
                }
                break;
            }
            _ => {}
        }
        if lines.navigate_nth(&mut writing, at, key, &codes) {
            continue;
        }
        let Some(line) = writing.lines.get_mut(at).and_then(Option::as_mut) else {
            break;
        };
        if key.logical_key == Key::Enter {
            line.edits.line_break(&mut line.text, line.most);
        } else {
            let clipboard = clipboard.as_deref_mut();
            line.edits
                .key(&mut line.text, key, &codes, clipboard, line.most);
        }
    }
    let Some(line) = writing.line(at) else { return };
    if before != Some(line.text.revision()) {
        writing.tell(at, &mut page);
    }
    if let (Some(mut soft), Some(line)) = (soft, writing.line(at)) {
        let kind = match (line.secret, line.long) {
            (true, _) => FieldKind::Secret,
            (_, true) => FieldKind::Prose,
            _ => FieldKind::Name,
        };
        soft.serve(Place::Shell, kind, &line.text);
    }
}
