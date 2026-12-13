//! One-line editor, with a separate buffer for each audience. Only explicit
//! clipboard gestures read or write the system clipboard.
use baylee_client_core::{Phrase, cardsearch::Gesture};
use baylee_client_kit::{Role, controls::Kit, fonts::tf, glyph, palette, px_fixed, tokens};
use baylee_client_table::filterui::{self, Chords};
use baylee_world_protocol::CHAT_LIMIT;
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{
    Action, Chat,
    panel::{button, icon},
};

impl Chat {
    pub(super) fn poll_paste(&mut self) {
        if let Some(result) = self.paste.as_mut().and_then(ClipboardRead::poll_result) {
            self.paste = None;
            if let Ok(text) = result {
                self.insert(&text);
            }
        }
    }

    fn insert(&mut self, text: &str) {
        let field = self.draft_mut();
        let parts = field.segments();
        let used = parts.head.chars().count() + parts.tail.chars().count();
        let text: String = text
            .chars()
            .filter(|c| !c.is_control())
            .take(CHAT_LIMIT.saturating_sub(used))
            .collect();
        if !text.is_empty() {
            field.replace_selection(&text);
        }
    }

    pub(super) fn edit(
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
                    self.paste = Some(clipboard.fetch_text());
                    self.poll_paste();
                }
                return;
            }
            if key.eq_ignore_ascii_case("c") || key.eq_ignore_ascii_case("x") {
                let text = self.draft().segments().selected;
                if !text.is_empty()
                    && let Some(clipboard) = clipboard
                    && clipboard.set_text(text).is_ok()
                    && key.eq_ignore_ascii_case("x")
                {
                    self.draft_mut().delete_back();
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
                    gesture.on_field(self.draft_mut());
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

pub(super) struct Editor {
    pub(super) field: Entity,
    track: Entity,
    glyph: Entity,
    count: Entity,
    last: Option<Edit>,
}

impl Editor {
    pub(super) fn mount(commands: &mut Commands, kit: Kit, parent: Entity, chat: &Chat) -> Self {
        let m = kit.m;
        let row = commands
            .spawn((
                Node {
                    height: px_fixed(m.hit),
                    flex_shrink: 0.,
                    padding: UiRect::horizontal(m.px(3.)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(parent),
            ))
            .id();
        let field = commands
            .spawn((
                Role::Field,
                button(Action::Write),
                Node {
                    height: Val::Percent(100.),
                    flex_grow: 1.,
                    min_width: px_fixed(0.),
                    column_gap: m.px(7.),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(m.px(7.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(m.px(4.)),
                    ..default()
                },
                BackgroundColor(Color::BLACK.with_alpha(0.27)),
                ChildOf(row),
            ))
            .id();
        icon(commands, kit, field, glyph::CHAT, chat.tab.ink());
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
        let count = commands
            .spawn((
                Text::default(),
                tf(kit.fonts, m.small),
                TextColor(tokens::GOLD),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
                ChildOf(field),
            ))
            .id();
        let send = super::panel::square(commands, kit, row, Action::Send);
        let glyph = icon(commands, kit, send, glyph::SEND, tokens::MUTED);
        Self {
            field,
            track,
            glyph,
            count,
            last: None,
        }
    }

    pub(super) fn sync(&mut self, commands: &mut Commands, kit: Kit, chat: &Chat) {
        let field = chat.draft();
        let stamp = Edit {
            revision: field.revision(),
            cursor: field.cursor(),
            selection: field.selection(),
            typing: chat.typing,
        };
        if self.last.as_ref() == Some(&stamp) {
            return;
        }
        self.last = Some(stamp);
        let m = kit.m;
        let ink = chat.tab.ink();
        commands
            .entity(self.field)
            .insert(BorderColor::all(if chat.typing {
                ink
            } else {
                tokens::BORDER
            }));
        commands
            .entity(self.glyph)
            .insert(TextColor(if field.text().trim().is_empty() {
                tokens::MUTED
            } else {
                ink
            }));
        let chars = field.text().chars().count();
        commands
            .entity(self.count)
            .insert(Text::new(if chars >= CHAT_LIMIT - 20 {
                format!("{chars}/{CHAT_LIMIT}")
            } else {
                String::new()
            }));
        commands.entity(self.track).despawn_children();
        if !chat.typing {
            let (words, color) = if field.is_empty() {
                (Phrase::WorldChatPrompt.text(kit.lang()), tokens::MUTED)
            } else {
                (field.text(), tokens::INK)
            };
            self.run(commands, kit, words, color, false);
            return;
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
