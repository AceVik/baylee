//! Shared one-line editing for chat and adventurer names. Only explicit
//! clipboard gestures read or write the system clipboard.
use baylee_client_core::{cardsearch::Gesture, textbuf::TextBuffer};
use baylee_client_kit::{controls::Kit, fonts::tf, palette, px_fixed, tokens};
use baylee_client_table::filterui::{self, Chords};
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

pub(crate) struct Line<'a> {
    pub(crate) field: &'a mut TextBuffer,
    pub(crate) paste: &'a mut Option<ClipboardRead>,
    pub(crate) limit: usize,
}

impl Line<'_> {
    pub(crate) fn poll_paste(&mut self) {
        if let Some(result) = self.paste.as_mut().and_then(ClipboardRead::poll_result) {
            *self.paste = None;
            if let Ok(text) = result {
                self.insert(&text);
            }
        }
    }

    fn insert(&mut self, text: &str) {
        let field = &mut *self.field;
        let parts = field.segments();
        let used = parts.head.chars().count() + parts.tail.chars().count();
        let text: String = text
            .chars()
            .filter(|c| !c.is_control())
            .take(self.limit.saturating_sub(used))
            .collect();
        if !text.is_empty() {
            field.replace_selection(&text);
        }
    }

    pub(crate) fn edit(
        &mut self,
        event: &KeyboardInput,
        codes: &ButtonInput<KeyCode>,
        clipboard: Option<&mut Clipboard>,
    ) {
        let ctrl = codes.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
        let alt = codes.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
        let meta = codes.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
        if (meta || ctrl && !alt)
            && let Key::Character(key) = &event.logical_key
        {
            if key.eq_ignore_ascii_case("v") {
                if let Some(clipboard) = clipboard {
                    *self.paste = Some(clipboard.fetch_text());
                    self.poll_paste();
                }
                return;
            }
            if key.eq_ignore_ascii_case("c") || key.eq_ignore_ascii_case("x") {
                let text = self.field.segments().selected;
                if !text.is_empty()
                    && let Some(clipboard) = clipboard
                    && clipboard.set_text(text).is_ok()
                    && key.eq_ignore_ascii_case("x")
                {
                    self.field.delete_back();
                }
                return;
            }
        }
        // Keep the text supplied by the layout (including AltGr and accents).
        if !meta
            && (!ctrl || alt)
            && let Some(text) = event
                .text
                .as_deref()
                .filter(|s| s.chars().any(|c| !c.is_control()))
        {
            self.insert(text);
        } else if let Some(gesture) = filterui::gesture(event, Chords::read(codes)) {
            match gesture {
                Gesture::Insert(text) => self.insert(&text),
                gesture => {
                    gesture.on_field(self.field);
                }
            }
        }
    }
}

#[derive(Component)]
pub(super) struct Caret;

#[derive(Component)]
pub(super) struct Track;

pub(super) fn reveal_caret(
    caret: Query<&UiGlobalTransform, With<Caret>>,
    mut track: Query<(&UiGlobalTransform, &ComputedNode, &mut ScrollPosition), With<Track>>,
) {
    let (Ok(cursor), Ok((bounds, node, mut scroll))) = (caret.single(), track.single_mut()) else {
        return;
    };
    let (_, _, point) = cursor.to_scale_angle_translation();
    let (_, _, centre) = bounds.to_scale_angle_translation();
    let offset = point.x - centre.x;
    let edge = (node.size().x * 0.5 - 4.).max(0.);
    let delta = offset - offset.clamp(-edge, edge);
    if delta.abs() > 0.5 {
        let end = (node.content_size().x - node.size().x).max(0.) * node.inverse_scale_factor();
        let x = ((node.scroll_position.x + delta) * node.inverse_scale_factor()).clamp(0., end);
        if (x - scroll.x).abs() > 0.01 {
            scroll.x = x;
        }
    }
}

#[derive(PartialEq, Eq)]
struct Edit {
    revision: u64,
    cursor: usize,
    selection: Option<std::ops::Range<usize>>,
    typing: bool,
}

pub(crate) struct TrackView {
    track: Entity,
    last: Option<Edit>,
}

impl TrackView {
    pub(crate) fn mount(commands: &mut Commands, field: Entity) -> Self {
        let track = commands
            .spawn((
                Track,
                Node {
                    min_width: px_fixed(0.),
                    flex_grow: 1.,
                    flex_basis: px_fixed(0.),
                    overflow: Overflow::scroll_x(),
                    align_items: AlignItems::Center,
                    ..default()
                },
                ScrollPosition::default(),
                Pickable::IGNORE,
                ChildOf(field),
            ))
            .id();
        Self { track, last: None }
    }

    pub(crate) fn sync(
        &mut self,
        commands: &mut Commands,
        kit: Kit,
        field: &TextBuffer,
        typing: bool,
        hint: &str,
        ink: Color,
    ) -> bool {
        let stamp = Edit {
            revision: field.revision(),
            cursor: field.cursor(),
            selection: field.selection(),
            typing,
        };
        if self.last.as_ref() == Some(&stamp) {
            return false;
        }
        self.last = Some(stamp);
        let m = kit.m;
        commands.entity(self.track).despawn_children();
        if !typing {
            let (words, color) = if field.is_empty() {
                (hint, tokens::MUTED)
            } else {
                (field.text(), tokens::INK)
            };
            self.run(commands, kit, words, color, false);
            return true;
        }
        let seg = field.segments();
        self.run(commands, kit, seg.head, tokens::INK, false);
        if seg.caret_after_selection {
            self.run(commands, kit, seg.selected, tokens::INK, true);
        }
        commands.spawn((
            Caret,
            Node {
                width: px_fixed(2.),
                height: m.px(19.),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
            ChildOf(self.track),
        ));
        if !seg.caret_after_selection {
            self.run(commands, kit, seg.selected, tokens::INK, true);
        }
        self.run(commands, kit, seg.tail, tokens::INK, false);
        true
    }

    fn run(&self, commands: &mut Commands, kit: Kit, words: &str, color: Color, selected: bool) {
        if words.is_empty() {
            return;
        }
        let mut run = commands.spawn((
            Text::new(words),
            tf(kit.fonts, kit.m.small),
            TextLayout::no_wrap(),
            TextColor(color),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(self.track),
        ));
        if selected {
            run.insert(BackgroundColor(palette::SELECTION));
        }
    }
}
