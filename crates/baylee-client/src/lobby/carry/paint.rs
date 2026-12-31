//! Light lives apart from the controls, whose focus, colour and hit area
//! belong to the page. Only the hand moves on a pointer move.
use super::{
    DeckTab, Grip, Page, Target,
    action::Source,
    face::Face,
    places::{Board, Place},
};
use crate::shellkit::{controls::Kit, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

fn label(grip: &Grip, target: Target, lang: Lang) -> String {
    match target {
        Target::Tab(DeckTab::Side) => Phrase::BuildTabSide,
        Target::Tab(_) | Target::Body => Phrase::LibraryMain,
        Target::Leader => Phrase::BuildCommander,
        Target::Pick => Phrase::DraftPool,
        Target::Pool => Phrase::SeatRemove,
        Target::Seat(i) => return Phrase::SeatNumbered.fill(lang, &[&(i + 1).to_string()]),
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

fn colour(place: Place) -> Color {
    if place.reason.is_some() {
        tokens::MUTED
    } else if place.target == Target::Pool {
        tokens::DANGER
    } else {
        tokens::ACCENT
    }
}

/// What a place in the strip lies on. Folders belong to the book, whose places
/// are leather; everything else lies on the lobby's panel.
fn slab(target: Target, hot: bool) -> Color {
    match target {
        Target::Folder(_) if hot => Color::srgb(0.420, 0.205, 0.120),
        Target::Folder(_) => Color::srgb(0.305, 0.156, 0.098),
        _ => tokens::PANEL.with_alpha(1.),
    }
}

fn light(
    c: &mut Commands,
    area: Rect,
    ink: Color,
    hot: bool,
    allowed: bool,
    slab: Option<Color>,
) -> Entity {
    let edge = if !allowed {
        0.24
    } else if hot {
        1.
    } else {
        0.52
    };
    let ground = if let Some(slab) = slab {
        slab
    } else if !allowed {
        Color::BLACK.with_alpha(0.26)
    } else {
        ink.with_alpha(if hot { 0.061 } else { 0.022 })
    };
    let mut node = c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(area.min.x),
            top: px(area.min.y),
            width: px(area.width()),
            height: px(area.height()),
            border: UiRect::all(px(if hot { 2. } else { 1. })),
            border_radius: BorderRadius::all(px(8.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        Pickable::IGNORE,
        GlobalZIndex(tokens::z::TOOLTIP + 1),
        BackgroundColor(ground),
        BorderColor::all(ink.with_alpha(edge)),
    ));
    if hot && allowed {
        node.insert(Outline {
            width: px(3),
            offset: px(0),
            color: ink.with_alpha(0.14),
        });
    }
    node.id()
}

fn caption(grip: &Grip, hit: Option<Place>, lang: Lang) -> Option<(String, Color)> {
    let Some(place) = hit else {
        return matches!(grip.source, Source::Seat(..) | Source::Deck(..))
            .then(|| (grip.name.clone(), tokens::INK));
    };
    if let Some(why) = place.reason {
        return Some((why.text(lang).into(), tokens::MUTED));
    }
    let mut text = label(grip, place.target, lang);
    if matches!(place.target, Target::Seat(_)) {
        text = format!("{} → {text}", grip.name);
    }
    Some((text, colour(place)))
}

fn pill(c: &mut Commands, kit: Kit, text: String, ink: Color, width: f32, unit: f32) -> Entity {
    let root = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                left: px(0),
                width: px(width),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(tokens::z::TOOLTIP + 4),
            Pickable::IGNORE,
        ))
        .id();
    let panel = c
        .spawn((
            ChildOf(root),
            Node {
                padding: UiRect::axes(px(12. * unit), px(5. * unit)),
                max_width: percent(100),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(16. * unit)),
                ..default()
            },
            BorderColor::all(ink.with_alpha(0.72)),
            BackgroundColor(tokens::PANEL.with_alpha(0.99)),
            BoxShadow::new(Color::BLACK.with_alpha(0.58), px(0), px(3), px(0), px(9)),
            Pickable::IGNORE,
        ))
        .id();
    c.spawn((
        ChildOf(panel),
        Text::new(text),
        crate::hud::tf_bold(kit.fonts, 14. * unit),
        TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
        TextColor(ink),
        Pickable::IGNORE,
    ));
    root
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Pose {
    pub middle: Vec2,
    pub angle: f32,
    pub scale: f32,
}

impl Pose {
    pub fn draw(self, c: &mut Commands, face: &Face) {
        let v = self.middle - face.size * 0.5;
        c.entity(face.entity).try_insert(UiTransform {
            translation: Val2::px(v.x, v.y),
            rotation: Rot2::radians(self.angle),
            scale: Vec2::splat(self.scale),
        });
    }
}

/// Leave the destination and its neighbours readable, even when there
/// isn't enough room above the pointer for the picture and caption.
fn offset(
    place: Option<Place>,
    at: Vec2,
    screen: Vec2,
    half: Vec2,
    unit: f32,
    touch: bool,
) -> Vec2 {
    let up = if touch {
        half.y + 52. * unit
    } else {
        half.y * 0.55
    };
    let normal = Vec2::new(0., -up);
    let Some(p) = place else { return normal };
    let r = p.light;
    if p.strip {
        let y = if r.min.y >= 2. * half.y + 72. * unit {
            r.min.y - half.y - 56. * unit
        } else {
            r.max.y + half.y + 16. * unit
        };
        return Vec2::new(0., y - at.y);
    }
    // A short row of seats leaves a margin for the portrait. Keep the
    // table controls above it and the name of the other player in view.
    if matches!(p.target, Target::Seat(_)) && r.height() <= 108. * unit {
        let room = 132. * unit;
        let y = r.min.y + half.y + 12. * unit;
        if r.max.x + room <= screen.x {
            return Vec2::new(r.max.x + room * 0.5, y) - at;
        }
        if r.min.x >= room {
            return Vec2::new(r.min.x - room * 0.5, y) - at;
        }
    }
    if r.height() > 108. * unit {
        return normal;
    }
    if r.min.y >= 2. * half.y + 72. * unit {
        return Vec2::new(0., (r.min.y - half.y - 56. * unit - at.y).min(-up));
    }
    let gap = half.x.max(84. * unit) + 10. * unit;
    let x = if at.x + gap * 2. < screen.x {
        at.x + gap + 54. * unit
    } else {
        r.min.x.max(at.x - 106. * unit) - gap
    };
    Vec2::new(x - at.x, -up)
}

#[derive(Default)]
pub(super) struct Picture {
    pub face: Option<Face>,
    pub pose: Pose,
    lights: Vec<Entity>,
    pill: Option<(Entity, f32)>,
    pub board: Board,
    last: Option<Vec2>,
    lean: f32,
    offset: Option<Vec2>,
}

impl Picture {
    pub fn clear(&mut self, c: &mut Commands) {
        self.unlight(c);
        if let Some(face) = self.face.take() {
            c.entity(face.entity).try_despawn();
        }
    }

    pub fn unlight(&mut self, c: &mut Commands) {
        if let Some(dock) = self.board.dock.take() {
            c.entity(dock).try_insert(Visibility::Inherited);
        }
        for e in self
            .lights
            .drain(..)
            .chain(self.pill.take().map(|(e, _)| e))
        {
            c.entity(e).try_despawn();
        }
    }

    fn highlight(
        &mut self,
        c: &mut Commands,
        kit: Kit,
        grip: &Grip,
        board: Board,
        width: f32,
        unit: f32,
    ) {
        self.unlight(c);
        if let Some(dock) = board.dock {
            c.entity(dock).try_insert(Visibility::Hidden);
        }
        for (i, &p) in board.places.iter().enumerate() {
            let hot = Some(i) == board.hot;
            let ink = colour(p);
            let slab = p.strip.then(|| slab(p.target, hot));
            let e = light(c, p.light, ink, hot, p.reason.is_none(), slab);
            if p.strip {
                let text = if p.area.width() < 85. {
                    "…".into()
                } else {
                    label(grip, p.target, kit.lang())
                };
                c.spawn((
                    ChildOf(e),
                    Text::new(text),
                    crate::hud::tf_bold(kit.fonts, 15. * unit),
                    TextColor(if hot || p.reason.is_some() {
                        ink
                    } else {
                        tokens::INK
                    }),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            }
            self.lights.push(e);
        }
        if let Some(area) = board.mark
            && let Some(place) = board.hit()
        {
            self.lights
                .push(light(c, area, colour(place), true, true, None));
        }
        if let Some((text, ink)) = caption(grip, board.hit(), kit.lang()) {
            let span = match text.chars().count() {
                0..=4 => 92.,
                5..=12 => 146.,
                13..=16 => 202.,
                _ => 288.,
            };
            let width = width.min(span * unit);
            self.pill = Some((pill(c, kit, text, ink, width, unit), width));
        }
        self.board = board;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        c: &mut Commands,
        page: &Page,
        grip: &Grip,
        board: Board,
        at: Vec2,
        screen: Vec2,
        touch: bool,
        dt: f32,
    ) {
        let Some(fonts) = page.fonts.as_deref() else {
            return;
        };
        let unit = 1. / page.scale();
        let m = crate::lobby::header::kit_metrics(
            screen.x,
            screen.y,
            page.settings.as_ref().map_or_default(|s| s.text_size),
            *page.input,
        );
        let kit = Kit {
            fonts,
            m,
            language: page.state.lobby.lang(),
        };
        let width = (288. * unit).min(screen.x);
        let still = page.prefs.all().reduce_motion;
        let redraw = self.face.is_none() || self.board != board;
        if redraw {
            self.highlight(c, kit, grip, board, width, unit);
        }
        let face = self.face.get_or_insert_with(|| {
            Face::spawn(
                c,
                page,
                kit,
                grip,
                unit,
                m.frame == crate::shellkit::Frame::Phone,
            )
        });
        let half = face.size * 0.5;
        let dx = at.x - self.last.replace(at).unwrap_or(at).x;
        if dx.abs() > unit {
            self.lean = dx.signum() * 0.082;
        }
        let step = if still { 1. } else { 1. - (-28. * dt).exp() };
        let angle = if still {
            0.
        } else {
            self.pose.angle + (self.lean - self.pose.angle) * step
        };
        let scale = if still {
            1.
        } else {
            1. - (1. - self.pose.scale.max(0.83)) * (1. - step)
        };
        let margin = 8. * unit;
        let min = half + Vec2::splat(margin);
        let max = (screen - min - Vec2::Y * 58. * unit).max(min);
        let aim = offset(self.board.hit(), at, screen, half, unit, touch);
        let bias = self.offset.map_or(aim, |old| old.lerp(aim, step));
        self.offset = Some(bias);
        let middle = (at + bias).clamp(min, max);
        let pose = Pose {
            middle,
            angle,
            scale,
        };
        let moved = pose.middle != self.pose.middle;
        if pose != self.pose {
            pose.draw(c, face);
            self.pose = pose;
        }
        if (moved || redraw)
            && let Some((id, width)) = self.pill
        {
            let x = (middle.x - width * 0.5).clamp(0., screen.x - width);
            c.entity(id)
                .try_insert(UiTransform::from_translation(Val2::px(
                    x,
                    middle.y + half.y + margin,
                )));
        }
    }
}
