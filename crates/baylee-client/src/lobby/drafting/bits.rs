//! The small pieces every page of the draft is made of.
use super::act::Action;
use crate::hud::palette;
use crate::lobby::{LobbyState, Scrolled, orders, parts, press::Press};
use crate::shellkit::{
    Frame, controls,
    controls::{Kit, Live, Weight},
    px_fixed,
};
use baylee_cards::draft::DraftRoom;
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

/// What a page is drawn from.
#[derive(Clone, Copy)]
pub(super) struct Page<'a> {
    pub state: &'a LobbyState,
    pub kit: Kit<'a>,
    pub scroll: &'a Scrolled,
}

impl Page<'_> {
    pub fn lang(&self) -> Lang {
        self.kit.lang()
    }

    pub fn say(&self, phrase: Phrase) -> &'static str {
        phrase.text(self.lang())
    }

    pub fn phone(&self) -> bool {
        self.kit.m.frame == Frame::Phone
    }

    /// Whether a button that asks the gateway for something can be pressed:
    /// not while an earlier press is on its way.
    pub fn free(&self) -> Live<'static> {
        if self.state.draft.sending() {
            Live::No(self.say(Phrase::DraftSending))
        } else {
            Live::Yes
        }
    }

    /// Whether a second column has no room beside the first.
    pub fn one_column(&self) -> bool {
        matches!(
            self.kit.m.frame,
            Frame::Phone | Frame::Compact | Frame::Narrow
        )
    }

    /// The air around and between the parts of a running draft. A low window
    /// gives it to the cards.
    pub fn air(&self) -> (f32, f32) {
        let low = self.state.draft.window.y > 0. && self.state.draft.window.y < 900.;
        if self.phone() {
            (2., 4.)
        } else if low {
            (8., 8.)
        } else {
            (self.kit.m.body, self.kit.m.gap)
        }
    }
}

pub(super) fn button(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    text: &str,
    (weight, live): (Weight, Live),
    action: Action,
    stop: &'static str,
) -> Entity {
    let child = controls::button(c, page.kit, text, weight, live, None, Press::Draft(action));
    orders::stop(c, child, &orders::DRAFT, stop);
    c.entity(parent).add_child(child);
    child
}

/// A sign from the icon font, beside words of the same size.
pub(super) fn mark(c: &mut Commands, parent: Entity, page: Page, glyph: char, size: f32) {
    let mark = c
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(page.kit.fonts, size),
            TextColor(crate::hud::palette::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(mark);
}

/// Words that wrap where their line ends.
pub(super) fn words(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    let line = parts::line(c, page.kit, text, size, ink);
    c.entity(parent).add_child(line);
    line
}

/// Words that stay on one line.
pub(super) fn label(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    let line = controls::label(c, page.kit, text, size, ink);
    c.entity(parent).add_child(line);
    line
}

/// The same where the row may have too little room: the line gives way and
/// ends in an ellipsis.
pub(super) fn clipped(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    text: &str,
    size: f32,
    ink: Color,
) -> Entity {
    let font = crate::hud::tf(page.kit.fonts, size);
    let line = crate::lobby::decks::clipped_line(c, text, font, ink);
    c.entity(parent).add_child(line);
    line
}

pub(super) fn row(c: &mut Commands, parent: Entity, page: Page, wrap: bool) -> Entity {
    let group = parts::row(c, page.kit, wrap);
    c.entity(group)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    c.entity(parent).add_child(group);
    group
}

pub(super) fn column(c: &mut Commands, parent: Entity, gap: f32) -> Entity {
    let group = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(gap),
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(group);
    group
}

pub(super) fn grow(c: &mut Commands, parent: Entity) {
    let spacer = parts::grow(c);
    c.entity(parent).add_child(spacer);
}

/// One line in the colour of what it says.
pub(super) fn notice(c: &mut Commands, parent: Entity, page: Page, text: &str, ink: Color) {
    words(c, parent, page, text, page.kit.m.text, ink);
}

/// How a chair is called. The house's chairs all carry the same name, so
/// each says which one it is.
pub(super) fn chair(room: &DraftRoom, seat: usize) -> String {
    match room.players.get(seat).map(String::as_str) {
        Some("AI") | None => format!("AI {}", seat + 1),
        Some(name) => name.to_owned(),
    }
}

/// The round a chair is known by: its number, or a tick once it answered.
pub(super) fn disc(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    side: f32,
    mark: &str,
    own: bool,
    icon: bool,
) -> Entity {
    let kit = page.kit;
    let ink = if own { palette::INK } else { palette::MUTED };
    let size = side * 0.6;
    let face = c
        .spawn((
            Node {
                width: px_fixed(side),
                height: px_fixed(side),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(side / 2.)),
                ..default()
            },
            BackgroundColor(palette::PANEL_HOT),
            BorderColor::all(if own { palette::ACCENT } else { palette::MUTED }),
            Pickable::IGNORE,
        ))
        .id();
    let font = if icon {
        crate::hud::icon_tf(kit.fonts, size)
    } else {
        crate::hud::tf_bold(kit.fonts, size)
    };
    let text = c
        .spawn((
            Text::new(mark),
            font,
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(face).add_child(text);
    c.entity(parent).add_child(face);
    face
}

pub(super) fn icon(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    glyph: char,
    size: f32,
    ink: Color,
) {
    let sign = c
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(page.kit.fonts, size),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(sign);
}
