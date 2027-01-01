//! A source viewer lives exactly as long as its part of the sheet.
//! Its scrollbar sees a full-height child. Only exposed strips have text.

use super::blocks::{self, Room};
use super::{Page, stops};
use crate::hud::{UiFonts, glyph};
use crate::lobby::LobbyState;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{Activated, ShellField};
use crate::shellkit::{ShellMetrics, px_fixed};
use crate::ui_button::{Clicks, UiButton};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::code::{Book, Language};
use baylee_client_core::manage::desk::sheet::Tone;
use baylee_client_kit::fonts::{tf, tf_bold};
use baylee_client_kit::{scroll::WheelScrolls, scrollbars};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;

mod rows;

#[derive(Clone, Copy, PartialEq, Eq, Component)]
#[require(UiButton)]
pub(super) struct Press(pub(super) Entity, pub(super) Do);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Do {
    Copy(Option<usize>),
    Fold(usize),
    Wrap,
    Step(bool),
    Pan(bool),
}

#[derive(Component)]
pub(super) struct Viewer {
    book: Book,
    needle: String,
    field: Entity,
    count: Entity,
    tools: Entity,
    band: Entity,
    paper: Entity,
    m: ShellMetrics,
    lang: Lang,
    names: stops::Names,
    pitch: f32,
    gutter: f32,
    drawn: Vec<(usize, Entity)>,
}

impl Viewer {
    fn height(&self) -> f32 {
        self.pitch * self.book.height().max(1) as f32
    }

    fn window(&self) -> f32 {
        self.height().min(
            self.pitch
                * if self.m.on_a_phones_glass() {
                    5.0
                } else {
                    14.0
                },
        )
    }

    fn size(&self, commands: &mut Commands) {
        for (entity, height) in [(self.paper, self.height()), (self.band, self.window())] {
            commands
                .entity(entity)
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.height = px_fixed(height);
                    n.flex_shrink = 0.0;
                });
        }
    }

    fn buttons(&self, commands: &mut Commands, kit: Kit, id: Entity) {
        let wrap = if self.book.wraps() {
            Phrase::ManageCodeStraight
        } else {
            Phrase::ManageCodeWrap
        };
        // The steps belong to the search field on their left.
        let buttons = [
            (Some(glyph::CHEVRON_UP), "", Do::Step(true)),
            (Some(glyph::CHEVRON_DOWN), "", Do::Step(false)),
            (None, wrap.text(self.lang), Do::Wrap),
            (
                Some(glyph::COPY),
                Phrase::ManageCodeAll.text(self.lang),
                Do::Copy(None),
            ),
            (Some(glyph::CHEVRON_LEFT), "", Do::Pan(false)),
            (Some(glyph::CHEVRON_RIGHT), "", Do::Pan(true)),
        ];
        commands.entity(self.tools).despawn_children();
        let show = if self.book.wraps() || self.book.columns() == 0 {
            4
        } else {
            6
        };
        for (i, (icon, label, action)) in buttons.into_iter().take(show).enumerate() {
            let button = controls::button_compact_squared(
                commands,
                kit,
                icon,
                label,
                Weight::Secondary,
                Live::Yes,
                (Press(id, action), stops::nth(self.names.foot, i)),
            );
            touch(commands, button, kit);
            commands.entity(self.tools).add_child(button);
        }
    }
}

pub(super) fn touch(commands: &mut Commands, button: Entity, kit: Kit) {
    let hit = kit.m.hit;
    commands
        .entity(button)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.min_width = px_fixed(hit);
            n.min_height = px_fixed(hit);
        });
}

fn bar(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn viewport(commands: &mut Commands, kit: Kit) -> (Entity, Entity, Entity) {
    let id = commands
        .spawn((
            Node {
                overflow: Overflow::scroll_y(),
                ..default()
            },
            WheelScrolls,
            ScrollPosition::default(),
            BackgroundColor(kit.look().opaque),
            Pickable::default(),
        ))
        .id();
    let paper = commands
        .spawn((
            Node {
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(id).add_child(paper);
    let band = scrollbars::band_overlaid(commands, id, kit.m.on_a_phones_glass(), 16.0);
    scrollbars::keep_hour(commands, band, kit.m.hour);
    (id, paper, band)
}

pub(super) fn draw(
    commands: &mut Commands,
    room: Room,
    lang: Language,
    text: &str,
    title: &str,
    names: stops::Names,
) -> Entity {
    let Room { kit, wide, .. } = room;
    let m = kit.m;
    let phone = m.on_a_phones_glass();
    let card = blocks::card(commands, kit);
    let (id, paper, band) = viewport(commands, kit);
    let header = bar(commands, kit);
    commands
        .entity(header)
        .entry::<Node>()
        .and_modify(|mut n| n.align_self = AlignSelf::Stretch);
    let caption = commands
        .spawn((
            Text::new(title),
            tf_bold(kit.fonts, m.text),
            TextColor(kit.look().ink),
            Node {
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let count = commands
        .spawn((
            Text::default(),
            tf(kit.fonts, m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    let hint = Phrase::ManageCodeFind.text(kit.lang());
    let field = controls::field(
        commands,
        kit,
        glyph::MAGNIFIER,
        "",
        hint,
        (
            super::Field::Source,
            ShellField::new("", hint),
            stops::on_page(names.head),
        ),
    );
    commands
        .entity(field)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = m.px(190.0);
            n.max_width = percent(100);
            n.min_height = px_fixed(m.hit);
        });
    let tools = bar(commands, kit);
    commands
        .entity(header)
        .add_children(&[caption, field, count, tools]);
    commands.entity(card).add_children(&[header, band]);
    let pitch = if phone {
        m.hit.max(m.small * 1.94) + 2.0
    } else {
        (m.small * 1.95).ceil()
    };
    let gutter = (m.small * 4.5).max(m.hit) + pitch + 2.0;
    // Leave room for both continuation marks and the scrollbar.
    let width = (wide - blocks::rim(kit) - gutter - 16.0 - 3.0 * m.small).max(1.0);
    let book = Book::new(lang, text, phone, width, |ch| rows::advance(ch, m.small));
    if book.cut() {
        commands.entity(card).with_child((
            Text::new(Phrase::ManageCodeCut.text(kit.lang())),
            tf(kit.fonts, m.small),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ));
    }
    let viewer = Viewer {
        book,
        needle: String::new(),
        field,
        count,
        band,
        tools,
        paper,
        m,
        lang: kit.lang(),
        names,
        pitch,
        gutter,
        drawn: Vec::new(),
    };
    viewer.size(commands);
    viewer.buttons(commands, kit, id);
    commands.entity(id).insert(viewer);
    card
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn update(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    mut views: Query<(Entity, &mut Viewer, &mut ScrollPosition)>,
    fields: Query<Ref<ShellField>>,
    focus: Option<Res<InputFocus>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut clicks: Clicks<Press>,
    mut activated: MessageReader<Activated>,
    presses: Query<&Press>,
    mut state: Option<ResMut<LobbyState>>,
    mut page: ResMut<Page>,
    time: Res<Time>,
) {
    let mut actions = clicks.read();
    actions.extend(
        activated
            .read()
            .filter(|a| a.by_key)
            .filter_map(|a| presses.get(a.entity).ok().copied()),
    );
    let live = page.is_open() && !page.asks_something() && !page.right_ended();
    for (id, mut viewer, mut scroll) in &mut views {
        let v = viewer.bypass_change_detection();
        let kit = Kit {
            fonts: &fonts,
            m: v.m,
            language: v.lang,
        };
        let mut dirty = false;
        let mut jump = None;
        if let Ok(field) = fields.get(v.field)
            && field.is_changed()
            && field.value != v.needle
        {
            v.needle.clone_from(&field.value);
            jump = v.book.search(&v.needle);
            dirty = true;
        }
        if live
            && focus.as_ref().and_then(|f| f.get()) == Some(v.field)
            && let Some(keys) = keys.as_ref()
            && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        {
            actions.push(Press(
                id,
                Do::Step(keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])),
            ));
        }
        for &Press(_, action) in actions.iter().filter(|p| live && p.0 == id) {
            match action {
                Do::Copy(line) => {
                    let text = match line {
                        Some(n) => v.book.line(n),
                        None => Some(v.book.text()),
                    };
                    if let (Some(text), Some(state)) = (text, state.as_mut()) {
                        state.clipboard_out = Some(text.to_owned());
                        page.desk.say(
                            Phrase::ExportCopied.text(v.lang).to_owned(),
                            Tone::Good,
                            time.elapsed_secs_f64(),
                        );
                    }
                    continue;
                }
                Do::Fold(n) => v.book.fold(n),
                Do::Step(back) => jump = v.book.step(back),
                Do::Wrap => {
                    jump = Some(v.book.wrap((scroll.y / v.pitch) as usize));
                    v.buttons(&mut commands, kit, id);
                }
                Do::Pan(right) => v.book.pan(right),
            }
            dirty = true;
        }
        if dirty {
            let (at, total) = v.book.count();
            let count = if v.needle.is_empty() {
                String::new()
            } else {
                format!("{at} / {total}")
            };
            commands.entity(v.count).insert(Text::new(count));
            v.size(&mut commands);
            scroll.y = jump
                .map_or(scroll.y, |n| n as f32 * v.pitch)
                .clamp(0.0, v.height() - v.window());
        }
        v.paint(&mut commands, kit, id, scroll.y, dirty);
    }
}
