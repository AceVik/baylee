//! The words on the table: set in the plane of the plate, the label or the
//! page they stand on, as large as fits there.
//!
//! A carrier's words stand until they or the window change; what they are
//! coloured with, moment by moment, is [`super::light`]'s.

use super::Said;
use super::hand::Way;
use super::light::Letter;
use super::places::On;
use super::table::Rides;
use crate::hud::UiFonts;
use crate::lobby::{HubPress, LobbyState, Press};
use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::home::{
    Carrier, Fit, Layer, MASTER, Material, News, Page, Place, Says, Thing, View, What,
    size_that_fits,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::{
    ComputedTextBlock, FontCx, FontSize, FontSource, FontWeight, LayoutCx, LetterSpacing,
    LineHeight, RemSize, TextElement, TextPipeline,
};

/// The words are laid out this many times as large as they are drawn: turned
/// and sheared letters are read between the pixels of their atlas, and only
/// a larger one keeps them crisp.
const SHARP: f32 = 2.0;

/// The space between two lines, as a share of their type size.
const LEADING: f32 = 1.02;

/// How brass letters are spaced, in shares of their size.
const SPACED: f32 = 0.04;

/// The faces the table is written in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::lobby) enum Face {
    /// Raised letters on brass.
    Brass,
    /// A name in ink.
    Name,
    /// Plain ink.
    Plain,
    /// Slanted ink.
    Slant,
    /// A drawn sign.
    Sign,
}

/// A run of words in one face.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Part {
    pub(super) text: String,
    pub(super) face: Face,
    /// Its size as a share of the carrier's.
    pub(super) scale: f32,
    pub(super) ink: Color,
}

/// One line on a carrier.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Line {
    pub(super) parts: Vec<Part>,
    /// The space above it, in shares of the carrier's type size.
    pub(super) above: f32,
    /// How much of the carrier's width is left free after it.
    pub(super) beside: f32,
    /// What pressing this line alone does, where that is not what its place
    /// does.
    pub(super) press: Option<Press>,
}

/// Measures words before they are drawn.
#[derive(SystemParam)]
pub(super) struct Ruler<'w> {
    fonts: Res<'w, Assets<Font>>,
    pipeline: ResMut<'w, TextPipeline>,
    fonts_cx: ResMut<'w, FontCx>,
    layout_cx: ResMut<'w, LayoutCx>,
    rem: Res<'w, RemSize>,
}

impl Ruler<'_> {
    /// How wide these words are per pixel of type size, or `None` while
    /// their face is still being read.
    pub(super) fn width(&mut self, text: &str, face: Face, fonts: &UiFonts) -> Option<f32> {
        const AT: f32 = 100.0;
        if text.is_empty() {
            return Some(0.0);
        }
        let font = font_of(fonts, face, text, AT);
        let element = TextElement::Text {
            text,
            font: &font,
            color: Color::WHITE,
            line_height: LineHeight::RelativeToFont(1.0),
            letter_spacing: spacing(face, AT),
        };
        let mut block = ComputedTextBlock::default();
        let measured = self
            .pipeline
            .create_text_measure(
                Entity::PLACEHOLDER,
                &self.fonts,
                std::iter::once((Entity::PLACEHOLDER, 0, element)),
                1.0,
                &TextLayout::no_wrap(),
                &mut block,
                &mut self.fonts_cx,
                &mut self.layout_cx,
                Vec2::splat(1000.0),
                *self.rem,
            )
            .ok()?;
        Some(measured.max.x / AT)
    }

    /// How wide a line is per pixel of its carrier's type size.
    pub(super) fn line(&mut self, line: &Line, fonts: &UiFonts) -> Option<f32> {
        line.parts.iter().try_fold(0.0, |sum, part| {
            Some(sum + self.width(&part.text, part.face, fonts)? * part.scale)
        })
    }
}

/// How high a line stands per pixel of its carrier's type size.
pub(super) fn height(line: &Line) -> f32 {
    line.parts.iter().map(|p| p.scale).fold(0.0, f32::max) * LEADING
}

/// Cuts a name that is too long for its line even at the smallest size, and
/// says that it did.
fn cut(line: &mut Line, room: f32, least: f32, fonts: &UiFonts, ruler: &mut Ruler) -> Option<()> {
    let Some(last) = line.parts.len().checked_sub(1) else {
        return Some(());
    };
    while ruler.line(line, fonts)? * least > room {
        let text = &mut line.parts[last].text;
        let bare = text.trim_end_matches('\u{2026}').trim_end();
        let Some((end, _)) = bare.char_indices().last().filter(|(end, _)| *end > 0) else {
            break;
        };
        *text = format!("{}\u{2026}", bare[..end].trim_end());
    }
    Some(())
}

pub(in crate::lobby) fn font_of(fonts: &UiFonts, face: Face, text: &str, size: f32) -> TextFont {
    // The book's face has no Cyrillic; the interface's own one has.
    let bare = text.chars().any(|c| ('\u{400}'..='\u{52f}').contains(&c));
    let (font, weight) = match (face, bare) {
        (Face::Brass, _) | (Face::Name, true) => (&fonts.bold, 400),
        (Face::Name, false) => (&fonts.serif, 700),
        (Face::Plain, false) => (&fonts.serif, 400),
        (Face::Plain, true) => (&fonts.text, 400),
        (Face::Slant, false) => (&fonts.serif_italic, 400),
        (Face::Slant, true) => (&fonts.italic, 400),
        (Face::Sign, _) => (&fonts.icons, 400),
    };
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(size),
        weight: FontWeight(weight),
        ..default()
    }
}

fn spacing(face: Face, size: f32) -> LetterSpacing {
    LetterSpacing::Px(if face == Face::Brass {
        size * SPACED
    } else {
        0.0
    })
}

/// Brass at rest.
pub(super) const BRASS: Color = Color::srgb(1.0, 0.910, 0.690);
/// Brass under the pointer.
pub(super) const HOT_BRASS: Color = Color::srgb(1.0, 0.965, 0.847);
/// The dark edge under raised letters.
pub(super) const EDGE: Color = Color::srgba(0.078, 0.039, 0.0, 0.9);
/// The light on their upper edge.
const SHINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);
/// The small shield before the rank.
pub(super) const SHIELD: &str = "\u{f132}";
/// Ink.
pub(super) const INK: Color = Color::srgb(0.102, 0.055, 0.012);
/// The faded ink of the drawing on the book's left page.
pub(super) const SEPIA: Color = Color::srgba(0.29, 0.19, 0.10, 0.78);
/// The ink of a line that asks for something.
pub(super) const RED: Color = Color::srgb(0.478, 0.078, 0.047);

/// A carrier's node, and what it was set from.
#[derive(Component, PartialEq, Clone, Debug)]
pub(super) struct Set {
    pub(super) thing: Thing,
    pub(super) what: What,
    lines: Vec<Line>,
    fit: Fit,
}

/// How long ago a carrier's words were set, for as long as they come up.
#[derive(Component)]
pub(super) struct Fresh(pub(super) f32);

/// The words' own trees, one for each table, children of the stage.
#[derive(Component)]
pub(super) struct Words(pub(super) View);

/// Which lines a carrier has.
pub(super) fn lines(says: &Says, thing: Thing, what: What, lang: Lang) -> Vec<Line> {
    let line = |text: String, face, scale, ink| Line {
        parts: vec![Part {
            text,
            face,
            scale,
            ink,
        }],
        above: 0.0,
        beside: 0.0,
        press: None,
    };
    if !says.of(thing).offered() {
        return Vec::new();
    }
    match what {
        What::Tables => says
            .card()
            .map(|n| line(n, Face::Name, 1.0, INK))
            .into_iter()
            .collect(),
        What::Portrait => says
            .page
            .as_ref()
            .and_then(Page::portrait)
            .map(|letters| line(letters, Face::Name, 1.0, SEPIA))
            .into_iter()
            .collect(),
        What::Name => {
            let Some(name) = thing.name(lang) else {
                return Vec::new();
            };
            let brass = thing
                .carriers()
                .iter()
                .any(|c| c.what == What::Name && c.material == Material::Brass);
            let mut set = vec![if brass {
                line(name.into(), Face::Brass, 1.0, BRASS)
            } else {
                line(name.into(), Face::Name, 1.0, INK)
            }];
            if thing == Thing::Place(Place::Tasks)
                && let Some(tasks) = says.tasks
            {
                set.push(line(tasks.text(lang), Face::Slant, 0.72, INK));
            }
            set
        }
        What::Who => {
            let Some(page) = &says.page else {
                return Vec::new();
            };
            let mut set = vec![line(page.name.clone(), Face::Name, 1.0, INK)];
            if let Some(rank) = &page.rank {
                let league = page.league.filter(|_| !page.away());
                let ink = league.map_or(INK, |league| {
                    let [r, g, b] = league.ink();
                    Color::srgb(r, g, b)
                });
                let mut second = line(rank.clone(), Face::Plain, 0.76, ink);
                if !page.away() {
                    second.parts.insert(
                        0,
                        Part {
                            text: SHIELD.into(),
                            face: Face::Sign,
                            scale: 0.6,
                            ink: SEPIA,
                        },
                    );
                    second.parts[1].text.insert(0, '\u{2002}');
                }
                set.push(second);
            }
            if let Some(news) = &page.news {
                let (face, ink) = if news.calls() {
                    (Face::Name, RED)
                } else {
                    (Face::Slant, INK)
                };
                let mut last = line(news.text(lang), face, 0.76, ink);
                last.above = 0.3;
                if page.award.is_some() && !page.away() {
                    // The seal lies there (`face.rs`), and the line is centred.
                    last.beside = 0.18;
                }
                last.press = match news {
                    News::Game | News::Table => {
                        Some(Press::Header(crate::lobby::header::HeaderPress::Return))
                    }
                    News::Draft => Some(Press::Draft(crate::lobby::drafting::Action::Open)),
                    News::SignIn | News::Connect => Some(Press::Hub(HubPress::SignOut)),
                    News::Version(_) | News::First | News::Deck(_) => None,
                };
                set.push(last);
            }
            set
        }
    }
}

/// Sets the words of every carrier whose words or window changed, and leaves
/// the others standing.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn write(
    mut commands: Commands,
    home: Res<super::Home>,
    said: Res<Said>,
    state: Res<LobbyState>,
    fonts: Option<Res<UiFonts>>,
    ruler: Option<Ruler>,
    stages: Query<Entity, With<super::scene::Stage>>,
    words: Query<(Entity, &Words)>,
    set_now: Query<(Entity, &Set)>,
    mut drawn: Local<Option<(Option<Fit>, Said, Lang)>>,
) {
    let now = (home.fit, said.clone(), state.lobby.lang());
    // A face that arrives late has other widths: everything is measured anew.
    let faces = ruler.as_ref().is_some_and(|r| r.fonts.is_changed());
    if drawn.as_ref() == Some(&now) && !faces && (home.fit.is_none() || !words.is_empty()) {
        return;
    }
    let (Some(fonts), Some(mut ruler), Ok(stage)) = (fonts, ruler, stages.single()) else {
        return;
    };
    let Some(fit) = home.fit else {
        for (old, _) in &words {
            commands.entity(old).try_despawn();
        }
        *drawn = Some(now);
        return;
    };
    let roots = [View::Home, View::Close].map(|view| {
        if let Some((root, _)) = words.iter().find(|(_, words)| words.0 == view) {
            return root;
        }
        commands
            .spawn((
                Words(view),
                ChildOf(stage),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                // Above the things' own rectangles.
                ZIndex(1),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .id()
    });
    for thing in Thing::ALL {
        for carrier in thing.carriers() {
            let next = Set {
                thing,
                what: carrier.what,
                lines: lines(&said.0, thing, carrier.what, state.lobby.lang()),
                fit,
            };
            let old = set_now
                .iter()
                .find(|(_, s)| s.thing == thing && s.what == carrier.what);
            if !faces && old.is_some_and(|(_, s)| *s == next) {
                continue;
            }
            // The words of a window drawn anew stand at once.
            let fresh = old.is_none_or(|(_, s)| s.lines != next.lines);
            if !next.lines.is_empty() {
                let Some(node) = set(&mut commands, &fonts, &mut ruler, &fit, carrier, &next)
                else {
                    // A face is still being read: again on the next frame.
                    return;
                };
                if fresh {
                    commands.entity(node).insert(Fresh(0.0));
                }
                commands.entity(node).insert(next);
                commands
                    .entity(roots[thing.view() as usize])
                    .add_child(node);
            }
            if let Some((old, _)) = old {
                commands.entity(old).try_despawn();
            }
        }
    }
    *drawn = Some(now);
}

/// The type size of each line: each as large as its width lets it, and all
/// of them no higher together than their carrier.
fn sizes(
    carrier: &Carrier,
    fit: &Fit,
    lines: &[Line],
    widths: &[f32],
    room: (f32, f32),
) -> Vec<f32> {
    let start = fit.size(carrier.size, carrier.least);
    let mut sizes: Vec<f32> = widths
        .iter()
        .map(|wide| size_that_fits(start, carrier.least, (*wide, 0.0), room).0)
        .collect();
    let high = |sizes: &[f32]| -> f32 {
        lines
            .iter()
            .zip(sizes)
            .map(|(line, size)| (line.above + height(line)) * size)
            .sum()
    };
    while high(&sizes) > room.1 && sizes.iter().any(|s| *s > carrier.least) {
        for size in &mut sizes {
            *size = (*size - 0.5).max(carrier.least);
        }
    }
    sizes
}

/// A carrier's lines as they fit: cut where they must be, and the type size
/// of each. `None` while a face is still being read.
pub(super) fn fitted(
    ruler: &mut Ruler,
    fonts: &UiFonts,
    fit: &Fit,
    carrier: &Carrier,
    lines: &[Line],
) -> Option<(Vec<Line>, Vec<f32>)> {
    let area = fit.area(carrier.area);
    let room = (area.width(), area.height());
    let mut lines = lines.to_vec();
    let mut widths = Vec::with_capacity(lines.len());
    for line in &mut lines {
        let share = 1.0 - line.beside;
        cut(line, room.0 * share, carrier.least, fonts, ruler)?;
        widths.push(ruler.line(line, fonts)? / share);
    }
    let sizes = sizes(carrier, fit, &lines, &widths, room);
    Some((lines, sizes))
}

/// The layer these words lie on and move with, if it is one that moves: the
/// folded card and the label before the hourglass stay on the table.
fn layer_under(thing: Thing, what: What) -> Option<Layer> {
    match (thing, what) {
        (Thing::Place(Place::Tasks) | Thing::Kind(_), _) | (_, What::Tables) => None,
        (Thing::Place(place), _) => Some(place.layer()),
    }
}

/// Sets a carrier's lines into its plane. Returns the carrier's node.
#[allow(clippy::too_many_lines)] // one tree, read top to bottom
fn set(
    commands: &mut Commands,
    fonts: &UiFonts,
    ruler: &mut Ruler,
    fit: &Fit,
    carrier: &Carrier,
    next: &Set,
) -> Option<Entity> {
    let area = fit.area(carrier.area);
    let room = (area.width(), area.height());
    let (lines, sizes) = fitted(ruler, fonts, fit, carrier, &next.lines)?;
    let plane = carrier.tilt.plane();
    let (x, y) = area.centre();
    let large = Vec2::new(room.0, room.1) * SHARP;
    let near = match next.thing.view() {
        View::Home => super::light::near_the_flame(carrier.area.centre()),
        // Their lantern does not flicker.
        View::Close | View::Book => 0.0,
    };
    let letter = |rest: Color, hot: Color| Letter {
        thing: next.thing,
        rest,
        hot,
        near,
    };
    let outer = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(x - large.x * 0.5),
                top: px(y - large.y * 0.5),
                width: px(large.x),
                height: px(large.y),
                ..default()
            },
            UiTransform {
                rotation: Rot2::radians(plane.outer),
                scale: Vec2::new(plane.stretch.0, plane.stretch.1) / SHARP,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let inner = commands
        .spawn((
            ChildOf(outer),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            UiTransform::from_rotation(Rot2::radians(plane.inner)),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(layer) = layer_under(next.thing, next.what) {
        let of = |share: f32, all: f32| share / 100.0 * all;
        let (x, y) = carrier.area.centre();
        commands.entity(outer).insert(Rides {
            layer,
            middle: (of(x, MASTER.0), of(y, MASTER.1)),
            rows: carrier.tilt.matrix(),
            sharp: SHARP,
            inner,
        });
    }
    for (line, size) in lines.iter().zip(&sizes) {
        let row = commands
            .spawn((
                ChildOf(inner),
                Node {
                    flex_shrink: 0.0,
                    align_items: AlignItems::Baseline,
                    margin: UiRect::top(px(line.above * size * SHARP)),
                    ..default()
                },
            ))
            .id();
        if let Some(press) = line.press {
            // Its own way, inside the place's.
            commands.entity(row).insert((
                Way(press),
                On(next.thing),
                crate::shellkit::pointer::Clickable,
            ));
        } else {
            commands.entity(row).insert(Pickable::IGNORE);
        }
        for part in &line.parts {
            let at = size * part.scale * SHARP;
            let label = (
                Text::new(part.text.clone()),
                font_of(fonts, part.face, &part.text, at),
                spacing(part.face, at),
                LineHeight::RelativeToFont(LEADING),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            );
            if carrier.material == Material::Brass {
                let cell = commands
                    .spawn((ChildOf(row), Node::default(), Pickable::IGNORE))
                    .id();
                commands.spawn((
                    ChildOf(cell),
                    label.clone(),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(-SHARP),
                        ..default()
                    },
                    TextColor(SHINE),
                    letter(SHINE, SHINE),
                    TextShadow {
                        // Its own line stands a pixel up already.
                        offset: Vec2::new(0.0, (1.5 * fit.u + 1.0) * SHARP),
                        color: EDGE,
                    },
                ));
                commands.spawn((
                    ChildOf(cell),
                    label,
                    TextColor(part.ink),
                    letter(part.ink, HOT_BRASS),
                ));
            } else {
                commands.spawn((
                    ChildOf(row),
                    label,
                    TextColor(part.ink),
                    letter(part.ink, part.ink),
                ));
            }
        }
    }
    Some(outer)
}
