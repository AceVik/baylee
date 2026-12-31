//! What the pages are written with: hands and inks, a group of rows, and the
//! small drawings that recur in every chapter.
//!
//! A chapter is written once, as [`Group`]s of [`Row`]s. A row knows its
//! height and draws itself into a box of whatever width its page gives it,
//! so the same chapter lies on a spread and on a phone's page.

use super::facts::Facts;
use super::{Lead, Point};
use crate::hud::{UiFonts, icon_tf};
use crate::lobby::home::{Face, font_of};
use crate::shellkit::focus::{OwnArrows, Stop};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::profilebook::Side;
use baylee_client_core::ranks::api::Rank;
use baylee_client_kit::elide::ElideText;
use baylee_client_table::rank_art::RankArt;
use bevy::a11y::AccessibilityNode;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use std::cell::Cell;

/// Ink, faded ink, the red of what waits or was lost, and a hairline.
pub(super) const INK: Color = Color::srgb(0.200, 0.153, 0.110);
pub(super) const FADED: Color = Color::srgb(0.220, 0.170, 0.122);
pub(super) const RED: Color = Color::srgb(0.370, 0.050, 0.040);
pub(super) const HAIR: Color = Color::srgba(0.541, 0.451, 0.333, 0.5);
/// What a progress line runs on, and the wash under a pointed row.
const PALE: Color = Color::srgba(0.200, 0.153, 0.110, 0.18);
/// The least type size.
const LEAST: f32 = 12.5;

/// How something is written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Hand {
    /// Names and matter.
    Serif,
    /// The same with more weight: what a line is about.
    Strong,
    /// The heaviest: a name, a key figure.
    Name,
    /// Second lines.
    Sans,
    /// Heads and ways on.
    Bold,
    /// Asides.
    Slant,
}

/// Where a word stands in its row.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum At {
    /// From the left edge.
    Left(f32),
    /// Its end, from the right edge.
    Right(f32),
}

type Draw<'a> = Box<dyn Fn(&mut Commands, &Pen, Entity, f32) + 'a>;

/// A row of a group.
pub(super) struct Row<'a> {
    pub h: f32,
    /// Which entry of its chapter's list it is, where it is one.
    pub item: Option<usize>,
    pub draw: Draw<'a>,
}

/// A heading with its rows.
pub(super) struct Group<'a> {
    pub side: Side,
    pub head: Option<String>,
    /// What stands at the heading's end, and where it leads.
    pub aside: Option<(String, Option<Lead>)>,
    pub gap: f32,
    /// The one line it says instead of its content.
    #[cfg(test)]
    pub says: Option<Phrase>,
    pub rows: Vec<Row<'a>>,
}

impl<'a> Group<'a> {
    pub fn new(side: Side, head: impl Into<String>) -> Self {
        Self {
            side,
            head: Some(head.into()),
            aside: None,
            gap: 12.0,
            #[cfg(test)]
            says: None,
            rows: Vec::new(),
        }
    }

    /// A group without a heading.
    pub fn bare(side: Side) -> Self {
        Self {
            head: None,
            ..Self::new(side, "")
        }
    }

    pub fn aside(mut self, text: String, lead: Option<Lead>) -> Self {
        self.aside = Some((text, lead));
        self
    }

    /// Bare paper between two things.
    pub fn space(self, h: f32) -> Self {
        self.row(h, |_, _, _, _| {})
    }

    pub fn row(mut self, h: f32, draw: impl Fn(&mut Commands, &Pen, Entity, f32) + 'a) -> Self {
        self.rows.push(Row {
            h,
            item: None,
            draw: Box::new(draw),
        });
        self
    }

    /// The row of an entry of the chapter's list.
    pub fn item(
        mut self,
        at: usize,
        h: f32,
        draw: impl Fn(&mut Commands, &Pen, Entity, f32) + 'a,
    ) -> Self {
        self.rows.push(Row {
            h,
            item: Some(at),
            draw: Box::new(draw),
        });
        self
    }

    /// A message in place of a group's content.
    pub fn message(
        #[allow(unused_mut)] mut self,
        line: Phrase,
        height: f32,
        draw: impl Fn(&mut Commands, &Pen, Entity, f32, Phrase) + 'a,
    ) -> Self {
        #[cfg(test)]
        {
            self.says = Some(line);
        }
        self.row(height, move |c, pen, row, w| draw(c, pen, row, w, line))
    }

    /// One faded line where the content would be.
    pub fn quiet(self, line: Phrase) -> Self {
        self.message(line, 34.0, |c, pen, row, w, line| {
            let text = line.text(pen.lang);
            pen.long(c, row, (Hand::Slant, 16.0, FADED), text, (0.0, 5.0, w));
        })
    }
}

/// The paper at its darkest where anything is written: in the shade beside
/// the fold, measured in the running client. Every ink is read against it,
/// so what is less important is written smaller and lighter in weight, not
/// paler.
#[cfg(test)]
const DARKEST_PAPER: Color = Color::srgb(0.671, 0.565, 0.451);

/// The paper itself, in the middle of a page.
pub(super) const PAPER: Color = Color::srgb(0.855, 0.769, 0.620);

/// The height of a heading, at a master 1080 high.
pub(super) const HEAD: f32 = 36.0;

/// The hand that writes one page.
pub(super) struct Pen<'a> {
    pub fonts: &'a UiFonts,
    pub lang: Lang,
    /// Every length is this many times its length at a master 1080 high.
    pub s: f32,
    /// How many layout units one point of the window is: more than one where
    /// the interface shrinks to fit a small window, which a page that has to
    /// be read there does not.
    pub point: f32,
    /// Whether fingers press here.
    pub touch: bool,
    /// How wide a column is, in layout units, how high one is, in the page's
    /// own, and how many lie open.
    pub wide: f32,
    pub tall: f32,
    pub columns: usize,
    /// Whether what cuts a list down is folded away: where a finger's room
    /// for every word would leave none for the list.
    pub folded: bool,
    /// The rank whose metal the ways on are written in.
    pub ink: Color,
    /// The same metal in more light, for large heavy letters and ornaments
    /// only: 3 : 1 on the darkest of the paper, the measure for large type.
    pub bright: Color,
    /// The metal itself, for the bookmark and the ribbon.
    pub metal: Color,
    pub order: &'static str,
    /// The page being written, and how many stops each has so far; the
    /// entries of a list are counted apart from both.
    pub page: Cell<Side>,
    pub stops: [Cell<usize>; 3],
}

/// A metal dark enough to be read on the page: its own colour in less light,
/// 4.5 : 1 on the darkest of the paper.
pub(super) fn league_ink(metal: Color) -> Color {
    dimmed(metal, 0.027)
}

/// The metal for letters 24 units high and more in the heavy hand, and for
/// ornaments: 3 : 1 on the darkest of the paper, so the league's colour is
/// still seen in it.
pub(super) fn league_ink_large(metal: Color) -> Color {
    dimmed(metal, 0.066)
}

/// A colour in so much less light that it is no brighter than `BRIGHTEST`.
fn dimmed(metal: Color, brightest: f32) -> Color {
    let light = metal.to_linear();
    let share = (brightest / light.luminance().max(0.001)).min(1.0);
    Color::LinearRgba(LinearRgba::rgb(
        light.red * share,
        light.green * share,
        light.blue * share,
    ))
}

impl<'f> Pen<'f> {
    /// The hand for a book that lies so.
    pub fn on(fonts: &'f UiFonts, lang: Lang, mount: &super::Mount) -> Self {
        Self {
            point: mount.point,
            touch: mount.kind == super::Kind::Page,
            wide: mount.columns[0].width(),
            tall: mount.high(),
            columns: mount.columns.len(),
            folded: mount.kind == super::Kind::Page,
            ..Self::plain(fonts, lang, mount.s)
        }
    }

    /// A hand for a line outside the chapters.
    pub fn plain(fonts: &'f UiFonts, lang: Lang, s: f32) -> Self {
        Self {
            fonts,
            lang,
            s,
            point: 1.0,
            touch: false,
            folded: false,
            wide: 0.0,
            tall: 0.0,
            columns: 1,
            ink: INK,
            bright: INK,
            metal: INK,
            order: super::ORDER.name,
            page: Cell::new(Side::Left),
            stops: [const { Cell::new(0) }; 3],
        }
    }
}

impl Pen<'_> {
    pub fn px(&self, at_full: f32) -> f32 {
        at_full * self.s
    }

    pub fn size(&self, at_full: f32) -> f32 {
        (at_full * self.s).max(LEAST * self.point)
    }

    /// About how wide this is set.
    pub fn breadth_of(&self, text: &str, size: f32) -> f32 {
        breadth(text) * self.size(size)
    }

    /// A length that never falls under so many points.
    pub fn least(&self, at_full: f32, points: f32) -> f32 {
        self.px(at_full).max(points * self.point)
    }

    /// The size, at most `size`, at which all of these fit into `room`.
    pub fn fitting<'n>(&self, names: impl Iterator<Item = &'n str>, room: f32, size: f32) -> f32 {
        let widest = names.map(breadth).fold(0.0, f32::max);
        if widest <= 0.0 {
            return size;
        }
        (room / widest / self.s).clamp(12.5, size.max(12.5))
    }

    /// A hand's face at a size of the full page.
    pub fn face(&self, hand: Hand, text: &str, size: f32) -> TextFont {
        self.font(hand, text, self.size(size))
    }

    fn font(&self, hand: Hand, text: &str, size: f32) -> TextFont {
        let handle = |font: &Handle<Font>| TextFont {
            font: FontSource::Handle(font.clone()),
            font_size: FontSize::Px(size),
            ..default()
        };
        match hand {
            Hand::Serif => font_of(self.fonts, Face::Plain, text, size),
            // The book's face has no Cyrillic, and the interface's own one
            // no weights between its files: there the bold one is both.
            Hand::Strong | Hand::Name if cyrillic(text) => handle(&self.fonts.bold),
            Hand::Strong => TextFont {
                weight: FontWeight(600),
                ..font_of(self.fonts, Face::Plain, text, size)
            },
            Hand::Name => TextFont {
                weight: FontWeight(720),
                ..font_of(self.fonts, Face::Plain, text, size)
            },
            Hand::Slant => font_of(self.fonts, Face::Slant, text, size),
            Hand::Sans if size < 15.0 * self.point => handle(&self.fonts.medium),
            Hand::Sans => handle(&self.fonts.text),
            Hand::Bold => handle(&self.fonts.bold),
        }
    }

    /// A word on its own line, `y` from the row's top.
    pub fn word(
        &self,
        c: &mut Commands,
        row: Entity,
        (hand, size, ink): (Hand, f32, Color),
        text: impl Into<String>,
        (at, y): (At, f32),
    ) -> Entity {
        let text = text.into();
        let font = self.font(hand, &text, self.size(size));
        let mut node = Node {
            position_type: PositionType::Absolute,
            top: px(self.px(y)),
            ..default()
        };
        match at {
            At::Left(x) => node.left = px(x),
            At::Right(x) => node.right = px(x),
        }
        let words = (
            Text::new(text),
            font,
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        );
        c.spawn((ChildOf(row), node, words)).id()
    }

    /// A name that is cut where its room ends.
    pub fn name(
        &self,
        c: &mut Commands,
        row: Entity,
        (hand, size, ink): (Hand, f32, Color),
        text: &str,
        (x, y, room): (f32, f32, f32),
    ) {
        let hold = c
            .spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(self.px(y)),
                    width: px(room.max(0.0)),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.spawn((
            ChildOf(hold),
            Text::new(text),
            self.font(hand, text, self.size(size)),
            TextColor(ink),
            TextLayout::no_wrap(),
            ElideText::new(text.to_owned()),
            Pickable::IGNORE,
        ));
    }

    /// A name under a drawing: centred, cut where its cell ends.
    pub fn under(
        &self,
        c: &mut Commands,
        row: Entity,
        (hand, size, ink): (Hand, f32, Color),
        text: &str,
        (from, y, to): (f32, f32, f32),
    ) {
        let hold = c
            .spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(from),
                    top: px(self.px(y)),
                    width: px((to - from).max(0.0)),
                    justify_content: JustifyContent::Center,
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.spawn((
            ChildOf(hold),
            Node {
                min_width: px(0),
                ..default()
            },
            Text::new(text),
            self.font(hand, text, self.size(size)),
            TextColor(ink),
            TextLayout::no_wrap(),
            ElideText::new(text.to_owned()),
            Pickable::IGNORE,
        ));
    }

    /// Running text that breaks into lines.
    pub fn long(
        &self,
        c: &mut Commands,
        row: Entity,
        (hand, size, ink): (Hand, f32, Color),
        text: &str,
        (x, y, room): (f32, f32, f32),
    ) {
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(self.px(y)),
                width: px(room.max(0.0)),
                ..default()
            },
            Text::new(text),
            self.font(hand, text, self.size(size)),
            TextColor(ink),
            Pickable::IGNORE,
        ));
    }

    /// A flat piece of ink.
    #[allow(clippy::unused_self)] // every stroke is the pen's
    pub fn ink(
        &self,
        c: &mut Commands,
        row: Entity,
        (x, y, wide, high): (f32, f32, f32, f32),
        ink: Color,
    ) {
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(wide.max(0.0)),
                height: px(high),
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ));
    }

    /// A line that is gone this far, at `y` (at full size).
    pub fn progress(
        &self,
        c: &mut Commands,
        row: Entity,
        (x, y, wide): (f32, f32, f32),
        share: f32,
    ) {
        let high = self.least(4.0, 2.5);
        self.ink(c, row, (x, self.px(y), wide, high), PALE);
        self.ink(
            c,
            row,
            (x, self.px(y), wide * share.clamp(0.0, 1.0), high),
            INK,
        );
    }

    /// Won in ink, drawn in half ink, lost as an outline.
    #[allow(clippy::cast_precision_loss)] // a few hundred games
    pub fn balance(
        &self,
        c: &mut Commands,
        row: Entity,
        (x, y, wide): (f32, f32, f32),
        [won, drawn, lost]: [u32; 3],
    ) {
        let all = won.saturating_add(drawn).saturating_add(lost);
        if all == 0 {
            return;
        }
        let high = self.least(9.0, 6.0);
        let part = |n: u32| wide * n as f32 / all as f32;
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(self.px(y)),
                width: px(wide),
                height: px(high),
                border: UiRect::all(px(self.point)),
                ..default()
            },
            BorderColor::all(FADED),
            Pickable::IGNORE,
        ));
        self.ink(c, row, (x, self.px(y), part(won), high), INK);
        self.ink(
            c,
            row,
            (x + part(won), self.px(y), part(drawn), high),
            INK.with_alpha(0.45),
        );
    }

    /// A line through values, its last point red.
    #[allow(clippy::cast_precision_loss)] // a few dozen points
    pub fn curve(
        &self,
        c: &mut Commands,
        row: Entity,
        (x, y, wide, tall): (f32, f32, f32, f32),
        values: &[i32],
        (low, high): (f32, f32),
    ) {
        if values.len() < 2 {
            return;
        }
        let span = (high - low).max(1.0);
        let step = wide / (values.len() - 1) as f32;
        let at = |i: usize| {
            Vec2::new(
                x + step * i as f32,
                y + tall * (1.0 - (values[i] as f32 - low) / span),
            )
        };
        let thick = self.least(2.0, 1.4);
        for i in 1..values.len() {
            let (from, to) = (at(i - 1), at(i));
            let along = to - from;
            let length = along.length() + thick * 0.5;
            let middle = (from + to) * 0.5;
            c.spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(middle.x - length * 0.5),
                    top: px(middle.y - thick * 0.5),
                    width: px(length),
                    height: px(thick),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(along.y.atan2(along.x))),
                BackgroundColor(INK),
                Pickable::IGNORE,
            ));
        }
        self.dot(c, row, at(values.len() - 1), 4.0, RED);
    }

    pub fn dot(&self, c: &mut Commands, row: Entity, at: Vec2, radius: f32, ink: Color) {
        let r = self.least(radius, 2.5);
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x - r),
                top: px(at.y - r),
                width: px(r * 2.0),
                height: px(r * 2.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ));
    }

    /// A round spot of this colour, by its middle and its width.
    #[allow(clippy::unused_self)] // every stroke is the pen's
    pub fn round(
        &self,
        c: &mut Commands,
        row: Entity,
        (x, y, wide): (f32, f32, f32),
        colour: Color,
    ) {
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - wide * 0.5),
                top: px(y - wide * 0.5),
                width: px(wide),
                height: px(wide),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(colour),
            Pickable::IGNORE,
        ));
    }

    /// A square the drawing `art` fills, by its middle.
    #[allow(clippy::unused_self)] // every stroke is the pen's
    pub fn art(
        &self,
        c: &mut Commands,
        row: Entity,
        (x, y, side): (f32, f32, f32),
        art: impl Bundle,
    ) -> Entity {
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - side * 0.5),
                top: px(y - side * 0.5),
                width: px(side),
                height: px(side),
                ..default()
            },
            art,
            Pickable::IGNORE,
        ))
        .id()
    }

    /// The ten placements run clockwise from the top of the ring.
    pub fn standing(
        &self,
        c: &mut Commands,
        row: Entity,
        at: (f32, f32, f32),
        standing: &baylee_client_core::ranks::api::Standing,
    ) {
        use baylee_client_core::ranks::api::Track;
        let count = standing.placement_games;
        if count >= 10 {
            self.insignia(c, row, at, standing.rank, standing.track == Track::Deck);
            return;
        }
        self.placement_ring(c, row, at, count);
    }

    pub fn placement_ring(&self, c: &mut Commands, row: Entity, at: (f32, f32, f32), count: u8) {
        use bevy::ui::{AngularColorStop, BorderGradient, ConicGradient};
        use std::f32::consts::TAU;
        let (x, y, side) = (at.0, at.1, at.2 * 0.88);
        let turn = TAU * f32::from(count) / 10.0;
        let rest = INK.with_alpha(0.18);
        let ring = c
            .spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - side * 0.5),
                    top: px(y - side * 0.5),
                    width: px(side),
                    height: px(side),
                    border: UiRect::all(px(side * 0.074)),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderGradient(vec![
                    ConicGradient::new(
                        UiPosition::CENTER,
                        vec![
                            AngularColorStop::new(self.ink, 0.0),
                            AngularColorStop::new(self.ink, turn),
                            AngularColorStop::new(rest, turn),
                            AngularColorStop::new(rest, TAU),
                        ],
                    )
                    .into(),
                ]),
                Pickable::IGNORE,
            ))
            .id();
        let label = format!("{count}/10");
        c.spawn((
            ChildOf(ring),
            self.font(Hand::Bold, &label, side * 0.34),
            Text::new(label),
            TextColor(INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
    }

    /// A rank's insignia, or the empty ring of one that is not earned yet.
    pub fn insignia(
        &self,
        c: &mut Commands,
        row: Entity,
        at: (f32, f32, f32),
        rank: Rank,
        deck: bool,
    ) {
        if let Some(art) = super::badge(rank, deck).filter(|art| art.is_placed()) {
            self.art(c, row, at, art);
            return;
        }
        let (x, y, side) = (at.0, at.1, at.2 * 0.72);
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x - side * 0.5),
                top: px(y - side * 0.5),
                width: px(side),
                height: px(side),
                border: UiRect::all(px(1.2 * self.point)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(FADED.with_alpha(0.55)),
            Pickable::IGNORE,
        ));
    }

    /// The mark of a result, told apart by its shape as well as its letter:
    /// a filled disc with the letter left bare for a game won, a ring for one
    /// lost, a disc filled to its half for a draw. `x` and `y` are its
    /// middle, `side` its width.
    pub fn outcome(
        &self,
        c: &mut Commands,
        row: Entity,
        won: Option<bool>,
        (x, y, side): (f32, f32, f32),
    ) {
        let (phrase, ink) = match won {
            Some(true) => (Phrase::BookMarkWon, INK),
            Some(false) => (Phrase::BookMarkLost, RED),
            None => (Phrase::BookMarkDrawn, FADED),
        };
        // A game won is the disc itself; the others are drawn as a line.
        let line = if won == Some(true) {
            0.0
        } else {
            (side * 0.075).max(1.2 * self.point)
        };
        let disc = c
            .spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - side * 0.5),
                    top: px(y - side * 0.5),
                    width: px(side),
                    height: px(side),
                    border: UiRect::all(px(line)),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor::all(ink),
                Pickable::IGNORE,
            ))
            .id();
        let letter = match won {
            Some(true) => {
                c.entity(disc).insert(BackgroundColor(ink));
                PAPER.lighter(0.08)
            }
            Some(false) => ink,
            None => {
                // The lower half filled.
                c.spawn((
                    ChildOf(disc),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(0),
                        bottom: px(0),
                        height: percent(50),
                        ..default()
                    },
                    BackgroundColor(ink.with_alpha(0.32)),
                    Pickable::IGNORE,
                ));
                INK
            }
        };
        let text = phrase.text(self.lang);
        c.spawn((
            ChildOf(disc),
            Text::new(text),
            self.font(Hand::Bold, text, side * 0.62),
            TextColor(letter),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
    }

    /// A small ornament between two parts of a page: a lozenge in the
    /// league's ink between two hairlines that thin out. `y` is its middle.
    pub fn flourish(&self, c: &mut Commands, row: Entity, (y, w): (f32, f32)) {
        let reach = (w * 0.2).min(self.px(120.0));
        let gem = self.least(7.0, 5.0);
        let gap = gem * 1.3;
        for (from, to, angle) in [
            (
                w * 0.5 - gap - reach,
                w * 0.5 - gap,
                LinearGradient::TO_LEFT,
            ),
            (
                w * 0.5 + gap,
                w * 0.5 + gap + reach,
                LinearGradient::TO_RIGHT,
            ),
        ] {
            c.spawn((
                ChildOf(row),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(from),
                    top: px(y - self.point * 0.5),
                    width: px(to - from),
                    height: px(self.point),
                    ..default()
                },
                BackgroundGradient::from(LinearGradient {
                    angle,
                    stops: vec![FADED.with_alpha(0.75).into(), FADED.with_alpha(0.0).into()],
                    ..default()
                }),
                Pickable::IGNORE,
            ));
        }
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(w * 0.5 - gem * 0.5),
                top: px(y - gem * 0.5),
                width: px(gem),
                height: px(gem),
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(45.0)),
            BackgroundColor(self.bright),
            Pickable::IGNORE,
        ));
    }

    /// How many lines running text of this size takes in `room`, at least
    /// one: a round measure, so a row can say its height before it is set.
    pub fn lines(&self, text: &str, size: f32, room: f32) -> f32 {
        // Words break before the edge: a line is rarely full.
        (breadth(text) * self.size(size) / (room.max(1.0) * 0.92))
            .ceil()
            .max(1.0)
    }

    /// Makes a box something to press or to point at. Its place in the tab
    /// order is the order it is written in.
    pub fn stop(&self, c: &mut Commands, on: Entity, lead: Lead, point: Point) {
        let side = self.page.get();
        let count = &self.stops[usize::from(side == Side::Right)];
        let id = super::keys::stop_id(side, count.get());
        count.set(count.get() + 1);
        self.pressed(c, on, id, lead, point);
    }

    /// The box of a list's entry. The entries have stops of their own, so that
    /// a word that comes or goes above them moves nobody's place.
    pub fn row(
        &self,
        c: &mut Commands,
        row: Entity,
        area: (f32, f32, f32, f32),
        lead: Lead,
        point: Point,
    ) -> Entity {
        let at = boxed(c, row, area);
        let count = &self.stops[2];
        let id = super::keys::row_id(count.get());
        count.set(count.get() + 1);
        self.pressed(c, at, id, lead, point);
        at
    }

    /// Something in an entry's row that the pointer can press by itself. The
    /// keys have the same way on the entry.
    pub fn beside(
        &self,
        c: &mut Commands,
        row: Entity,
        area: (f32, f32, f32, f32),
        lead: Lead,
        spoken: &str,
    ) -> Entity {
        let at = boxed(c, row, area);
        self.pressed(c, at, "", lead, Point::plain(spoken));
        c.entity(at).remove::<(Stop, OwnArrows)>();
        at
    }

    /// The bookmark in this place of its row.
    pub fn mark(
        &self,
        c: &mut Commands,
        on: Entity,
        at: usize,
        lead: Lead,
        name: &str,
        open: bool,
    ) {
        self.pressed(c, on, super::keys::MARKS[at], lead, Point::plain(name));
        c.entity(on).insert(crate::shellkit::focus::Current(open));
    }

    /// A stop with a name of its own.
    pub fn named(&self, c: &mut Commands, on: Entity, id: &'static str, lead: Lead, spoken: &str) {
        self.pressed(c, on, id, lead, Point::plain(spoken));
    }

    fn pressed(&self, c: &mut Commands, on: Entity, id: &'static str, lead: Lead, point: Point) {
        let mut node = accesskit::Node::new(match lead {
            Lead::Note => accesskit::Role::Image,
            Lead::Go(..) if super::keys::MARKS.contains(&id) => accesskit::Role::Tab,
            _ => accesskit::Role::Link,
        });
        node.set_label(point.spoken.clone());
        // What is one of the lobby's own presses goes the lobby's own way.
        if let Lead::Press(press) = &lead {
            c.entity(on).insert(*press);
        }
        if let Lead::Contact(press) = &lead {
            c.entity(on).insert(press.clone());
        }
        if let Lead::Wear(deck) = &lead {
            c.entity(on)
                .insert(crate::lobby::deck_appearance::OpenShelf(*deck));
        }
        c.entity(on).insert((
            AccessibilityNode(node),
            lead,
            point,
            Stop::new(self.order, id),
            OwnArrows,
            crate::ui_button::UiButton,
            Pickable::default(),
        ));
    }

    /// A box in a row that can be pressed.
    pub fn field(
        &self,
        c: &mut Commands,
        row: Entity,
        area: (f32, f32, f32, f32),
        lead: Lead,
        point: Point,
    ) -> Entity {
        let at = boxed(c, row, area);
        self.stop(c, at, lead, point);
        at
    }

    /// A way on: its word and a small sign, in the league's ink.
    pub fn way(
        &self,
        c: &mut Commands,
        row: Entity,
        (text, ink): (&str, Color),
        (at, y): (At, f32),
        lead: Lead,
    ) {
        let size = self.size(16.0);
        let reach = size * 0.5;
        // A finger gets its 44 points, the words stay where they are.
        let above = if self.touch {
            (44.0 * self.point - size * 1.2) * 0.5
        } else {
            reach * 0.6
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            top: px(self.px(y) - above),
            padding: UiRect::axes(px(reach), px(above)),
            ..default()
        };
        match at {
            At::Left(x) => node.left = px(x - reach),
            At::Right(x) => node.right = px(x - reach),
        }
        let words = format!("{text} \u{203a}");
        let hold = c.spawn((ChildOf(row), node)).id();
        c.spawn((
            ChildOf(hold),
            Text::new(words.clone()),
            self.font(Hand::Bold, &words, size),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
        self.stop(c, hold, lead, Point::plain(text));
    }

    /// A group's heading over its hairline.
    pub fn heading(&self, c: &mut Commands, row: Entity, group: &Group, w: f32) {
        let Some(head) = &group.head else {
            return;
        };
        let size = self.size(15.0);
        let text = head.to_uppercase();
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(self.px(4.0)),
                ..default()
            },
            Text::new(text.clone()),
            self.font(Hand::Bold, &text, size),
            LetterSpacing::Px(size * 0.13),
            TextColor(self.ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
        // Ruled as a ledger is: a firm line and a hairline under it.
        let rule = (self.px(4.0) + size * 1.35).round();
        let firm = self.least(1.6, 1.2);
        self.ink(c, row, (0.0, rule, w, firm), FADED.with_alpha(0.72));
        self.ink(
            c,
            row,
            (0.0, rule + firm + self.least(2.0, 1.6), w, self.point),
            HAIR,
        );
        match &group.aside {
            Some((text, Some(lead))) => {
                self.way(
                    c,
                    row,
                    (text, self.ink),
                    (At::Right(0.0), 3.0),
                    lead.clone(),
                );
            }
            Some((text, None)) => {
                self.word(
                    c,
                    row,
                    (Hand::Sans, 15.0, FADED),
                    text,
                    (At::Right(0.0), 4.0),
                );
            }
            None => {}
        }
    }

    /// A drawn sign.
    pub fn sign(
        &self,
        c: &mut Commands,
        row: Entity,
        sign: char,
        (x, y, size): (f32, f32, f32),
        ink: Color,
    ) {
        c.spawn((
            ChildOf(row),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                ..default()
            },
            Text::new(sign.to_string()),
            icon_tf(self.fonts, size),
            TextColor(ink),
            Pickable::IGNORE,
        ));
    }

    /// "38 W · 21 L · 2 D", without draws where there are none.
    pub fn record(&self, [won, drawn, lost]: [u32; 3]) -> String {
        // A Chinese or Japanese mark follows its number without a space.
        let gap = if matches!(self.lang, Lang::Ja | Lang::Ko) {
            ""
        } else {
            "\u{a0}"
        };
        [
            (won, Phrase::BookMarkWon),
            (lost, Phrase::BookMarkLost),
            (drawn, Phrase::BookMarkDrawn),
        ]
        .into_iter()
        .filter(|(n, mark)| *n > 0 || *mark != Phrase::BookMarkDrawn)
        .map(|(n, mark)| {
            format!(
                "{}{gap}{}",
                self.lang.grouped(n.into()),
                mark.text(self.lang)
            )
        })
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
    }

    /// Words in a row that lays them side by side.
    pub fn run(
        &self,
        c: &mut Commands,
        line: Entity,
        (hand, size, ink): (Hand, f32, Color),
        text: &str,
    ) -> Entity {
        c.spawn((
            ChildOf(line),
            Text::new(text),
            self.font(hand, text, self.size(size)),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
    }
}

/// An empty box in a row.
pub(super) fn boxed(
    c: &mut Commands,
    row: Entity,
    (x, y, wide, high): (f32, f32, f32, f32),
) -> Entity {
    c.spawn((
        ChildOf(row),
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            width: px(wide.max(0.0)),
            height: px(high),
            ..default()
        },
    ))
    .id()
}

/// Whether this is written in Cyrillic letters.
fn cyrillic(text: &str) -> bool {
    text.chars().any(|c| ('\u{400}'..='\u{52f}').contains(&c))
}

/// How wide a line is set, in shares of its size: a round measure for the
/// book's own face, whose Chinese, Japanese and Korean signs are square.
pub(super) fn breadth(text: &str) -> f32 {
    text.chars()
        .map(|c| match c {
            '\u{1100}'.. => 1.02,
            'i' | 'j' | 'l' | 't' | 'f' | 'r' | 'I' | ' ' | '.' | ',' | '\'' | '\u{b7}' => 0.32,
            'm' | 'w' | 'M' | 'W' => 0.86,
            _ if c.is_uppercase() || c >= '\u{370}' => 0.62,
            _ => 0.51,
        })
        .sum()
}

/// Wins of games in whole per cent.
pub(super) fn per_cent(wins: u32, games: u32) -> Option<u64> {
    (games > 0)
        .then(|| (u64::from(wins.min(games)) * 200 + u64::from(games)) / (2 * u64::from(games)))
}

/// The same with its sign.
pub(super) fn share(wins: u32, games: u32) -> Option<String> {
    per_cent(wins, games).map(|whole| format!("{whole}\u{202f}%"))
}

/// The brass of a book whose owner has no rank.
pub(super) const BRASS: Color = Color::srgb(0.780, 0.620, 0.340);

/// The metal of a book: its owner's best rank. None without one, and then
/// the bookmark is plain brass and the ribbon the painting's red.
pub(super) fn metal_of(facts: &Facts) -> Option<Color> {
    facts
        .standing()
        .and_then(|s| super::badge(s.rank, false))
        .filter(|art| art.is_placed())
        .map(RankArt::metal)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4.5 : 1 on the darkest of the paper, for every league.
    #[test]
    fn every_leagues_ink_can_be_read_on_the_page() {
        let paper = DARKEST_PAPER.to_linear().luminance();
        for tier in 0..=11 {
            let ink = league_ink(RankArt::tier_metal(tier))
                .to_linear()
                .luminance();
            let ratio = (paper + 0.05) / (ink + 0.05);
            assert!(ratio >= 4.5, "tier {tier}: {ratio}");
            let large = league_ink_large(RankArt::tier_metal(tier))
                .to_linear()
                .luminance();
            let ratio = (paper + 0.05) / (large + 0.05);
            assert!(ratio >= 3.0, "tier {tier}, large: {ratio}");
        }
        for ink in [INK, FADED, RED] {
            let ratio = (paper + 0.05) / (ink.to_linear().luminance() + 0.05);
            assert!(ratio >= 4.5, "{ink:?}: {ratio}");
        }
    }

    #[test]
    fn a_share_rounds_and_is_silent_without_games() {
        assert_eq!(share(0, 0), None);
        assert_eq!(share(2, 3).as_deref(), Some("67\u{202f}%"));
        assert_eq!(share(5, 3).as_deref(), Some("100\u{202f}%"));
    }

    /// What matters is heavier than what is told about it: a name over a
    /// strong line over plain matter, and the same holds in Cyrillic, which
    /// the book's own face has not.
    #[test]
    fn the_hands_differ_in_weight() {
        let fonts = UiFonts::default();
        let pen = Pen::plain(&fonts, Lang::En, 1.0);
        let weight = |hand| pen.face(hand, "Wanderer", 20.0).weight.0;
        assert!(weight(Hand::Name) >= 700);
        assert!(weight(Hand::Name) > weight(Hand::Strong));
        assert!(weight(Hand::Strong) >= weight(Hand::Serif) + 150);
        for hand in [Hand::Name, Hand::Strong] {
            let face = pen.face(
                hand,
                "\u{421}\u{442}\u{440}\u{430}\u{43d}\u{43d}\u{438}\u{43a}",
                20.0,
            );
            assert_eq!(face.font, pen.face(Hand::Bold, "x", 20.0).font, "{hand:?}");
        }
    }

    /// A game won, lost and drawn are three shapes, not three colours: a
    /// filled disc, a ring, a disc filled to its half. Each carries the
    /// language's own letter.
    #[test]
    fn a_result_is_told_by_its_shape() {
        use bevy::ecs::world::CommandQueue;
        for lang in Lang::ALL {
            let fonts = UiFonts::default();
            let pen = Pen::plain(&fonts, lang, 1.0);
            let mut shapes = Vec::new();
            for won in [Some(true), Some(false), None] {
                let mut world = World::new();
                let row = world.spawn_empty().id();
                let mut queue = CommandQueue::default();
                let mut c = Commands::new(&mut queue, &world);
                pen.outcome(&mut c, row, won, (20.0, 20.0, 21.0));
                queue.apply(&mut world);
                let mut discs =
                    world.query_filtered::<(&BackgroundColor, &Children), With<BorderColor>>();
                let (fill, inside) = discs.single(&world).expect("one disc");
                let filled = fill.0.alpha() > 0.5;
                let inside = inside.len();
                let mut letters = world.query::<&Text>();
                let letter = letters.single(&world).expect("one letter").0.clone();
                assert_eq!(letter.chars().count(), 1, "{lang:?}");
                shapes.push((filled, inside, letter));
            }
            // Filled with its letter; bare with its letter; a half and its letter.
            assert_eq!(
                shapes.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(),
                [(true, 1), (false, 1), (false, 2)],
                "{lang:?}"
            );
            assert!(shapes[0].2 != shapes[1].2 && shapes[1].2 != shapes[2].2);
        }
    }

    #[test]
    fn running_text_counts_its_lines_before_it_is_set() {
        let fonts = UiFonts::default();
        let pen = Pen::plain(&fonts, Lang::En, 1.0);
        let line = "This book was begun in March 2025.";
        assert!((pen.lines(line, 15.5, 2000.0) - 1.0).abs() < f32::EPSILON);
        let (wide, narrow) = (pen.lines(line, 15.5, 200.0), pen.lines(line, 15.5, 100.0));
        assert!(wide >= 2.0 && narrow > wide);
    }
}
