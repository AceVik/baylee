//! Temporary destinations keep both lists in reach even in a one-pane
//! builder. The same rectangles drive lighting and release.
use super::{DeckTab, Grip, Target, UiFonts, grasp};
use crate::shellkit::{px_fixed, surfaces, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

pub(super) fn strip(
    grip: &Grip,
    size: Vec2,
    from: Vec2,
    at: Vec2,
    dt: f32,
    offset: &mut f32,
) -> Vec<(Target, Rect)> {
    if grip.places.is_empty() || matches!(grip.places[0], Target::Pick | Target::Seat(_)) {
        return Vec::new();
    }
    let count = f32::from(u16::try_from(grip.places.len()).unwrap_or(u16::MAX));
    let gap = 8.;
    let view = (size.x - 32.).max(1.);
    let pitch = (view / count).clamp(142., 198.);
    let width = (pitch * count).min(view);
    let left = (size.x - width) * 0.5;
    let top = if from.y < size.y - 100. {
        size.y - 76.
    } else {
        14.
    };
    let high = 58.;
    if (top..=top + high).contains(&at.y) && (left..=left + width).contains(&at.x) {
        *offset = (*offset + grasp::edge_scroll(at.x - left, width, dt))
            .clamp(0., (pitch * count - width).max(0.));
    }
    grip.places
        .iter()
        .zip(0..u16::MAX)
        .filter_map(|(&place, i)| {
            let x = left + pitch * f32::from(i) - *offset;
            let rect = Rect::new(
                (x + gap * 0.5).max(left),
                top,
                (x + pitch - gap * 0.5).min(left + width),
                top + high,
            );
            (x < left + width && x + pitch > left && rect.width() > 10.).then_some((place, rect))
        })
        .collect()
}

fn label(grip: &Grip, target: Target, lang: Lang) -> String {
    match target {
        Target::Tab(DeckTab::Side) => Phrase::BuildTabSide,
        Target::Tab(_) | Target::Body => Phrase::BuildTabMain,
        Target::Leader => Phrase::BuildCommander,
        Target::Pick => Phrase::DraftPool,
        Target::Pool => Phrase::SeatRemove,
        Target::Seat(i) => return format!("P{}", i + 1),
        Target::Folder(i) => {
            return grip
                .folders
                .iter()
                .find(|(index, _)| *index == i)
                .map_or_default(|(_, g)| g.title(lang));
        }
    }
    .text(lang)
    .to_owned()
}

fn frame(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px_fixed(rect.min.x),
        top: px_fixed(rect.min.y),
        width: px_fixed(rect.width()),
        height: px_fixed(rect.height()),
        border: UiRect::all(px_fixed(2.)),
        border_radius: BorderRadius::all(px_fixed(10.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        overflow: Overflow::clip(),
        ..default()
    }
}

fn plaque(
    c: &mut Commands,
    fonts: &UiFonts,
    rect: Rect,
    text: String,
    edge: Color,
    hot: bool,
) -> Entity {
    let ink = if hot {
        tokens::INK_ON_LIGHT
    } else {
        tokens::INK
    };
    let panel = c
        .spawn((
            frame(rect),
            Pickable::IGNORE,
            GlobalZIndex(tokens::z::TOOLTIP + 2),
            BackgroundColor(if hot {
                edge
            } else {
                tokens::PANEL.with_alpha(1.)
            }),
            BorderColor::all(edge),
            surfaces::popover_shadow(),
        ))
        .id();
    let lines = if text.contains('\n') || text.chars().count() > 30 {
        2.
    } else {
        1.
    };
    let words = c
        .spawn((
            Text::new(text),
            crate::hud::tf_bold(fonts, 15.),
            bevy::text::LineHeight::Px(23.),
            TextColor(ink),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            Node {
                width: percent(94),
                height: px_fixed(23. * lines),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(panel).add_child(words);
    panel
}

/// Rebuild the labels only when the destination or viewport changes.
#[derive(Default)]
pub(super) struct Picture {
    labels: Vec<Entity>,
    ghost: Option<Entity>,
    strip: Vec<(Target, Rect)>,
    target: Option<(Target, Rect)>,
    reason: Option<Phrase>,
}

impl Picture {
    pub fn clear(&mut self, commands: &mut Commands) {
        for e in self.labels.drain(..).chain(self.ghost.take()) {
            commands.entity(e).try_despawn();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        c: &mut Commands,
        fonts: &UiFonts,
        grip: &Grip,
        lang: Lang,
        size: Vec2,
        at: Vec2,
        strip: Vec<(Target, Rect)>,
        target: Option<(Target, Rect)>,
        reason: Option<Phrase>,
    ) {
        let width = size.x.min(300.);
        let y = if at.y < 118. { at.y + 44. } else { at.y - 112. };
        let x = (at.x - width * 0.5).clamp(0., size.x - width);
        let rect = Rect::new(x, y, x + width, y + 66.);
        if let Some(ghost) = self.ghost
            && self.strip == strip
            && self.target == target
            && self.reason == reason
        {
            c.entity(ghost).try_insert(frame(rect));
            return;
        }
        self.clear(c);
        self.strip = strip;
        self.target = target;
        self.reason = reason;
        let edge = if reason.is_some() {
            tokens::DANGER
        } else {
            tokens::GOLD
        };
        let hot = target.map(|(place, _)| place);
        for &(place, area) in &self.strip {
            let selected = Some(place) == hot;
            let color = if selected { edge } else { tokens::BORDER };
            let text = if area.width() < 90. {
                "…".into()
            } else {
                label(grip, place, lang)
            };
            self.labels
                .push(plaque(c, fonts, area, text, color, selected));
        }
        if let Some((_, area)) = target
            && !self.strip.iter().any(|(_, rect)| *rect == area)
        {
            self.labels.push(
                c.spawn((
                    frame(area),
                    Pickable::IGNORE,
                    GlobalZIndex(tokens::z::TOOLTIP + 1),
                    BorderColor::all(edge),
                ))
                .id(),
            );
        }
        let name = if grip.name.chars().count() > 29 {
            format!("{}…", grip.name.chars().take(28).collect::<String>())
        } else {
            grip.name.clone()
        };
        let text = if let Some(why) = reason {
            why.text(lang).to_owned()
        } else if let Some(place) = hot {
            format!("{name}\n→ {}", label(grip, place, lang))
        } else {
            name
        };
        self.ghost = Some(plaque(c, fonts, rect, text, edge, false));
    }
}
