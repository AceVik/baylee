//! The opened guest book: its painting (`super::scene`), and ink on its two
//! pages. A front page, no profile: whatever a line names is one of the
//! lobby's own pages, and it leads there.
//!
//! Like the sheet on Play's step it is written again only when what it says
//! or where it lies changes.

mod portrait;
mod reads;

pub(super) use portrait::install;
pub(in crate::lobby) use reads::Seals;

use super::sheet::{Inked, TOUCHED, words};
use super::words::{Face, INK, RED, font_of};
use super::{Home, Staged, Ways};
use crate::ambience::Feel;
use crate::hud::UiFonts;
use crate::lobby::{HubPress, LobbyScreen, LobbyState, Press, orders};
use crate::shellkit::avatar::Portraits;
use crate::shellkit::focus::Stop;
use crate::update::{Shown, UpdateNotice};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::Fit;
use baylee_client_core::lobby::home::book::{self as says, Book, Line, Seal};
use baylee_client_kit::elide::ElideText;
use baylee_client_kit::motion::ReduceMotion;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;

/// Whether the book lies open, and what it asks of the profile.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Opened {
    /// It lies open: in front, or behind a page that was opened from it.
    pub(crate) open: bool,
    /// The profile is to open on its look, for the module that has one.
    pub(crate) customize: bool,
}

/// A press that belongs to the book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BookPress {
    /// Open it, or come back to it.
    Open,
    /// What there is to say about another version.
    News,
    /// The profile's look.
    Customize,
}

/// Type size at a master 1080 high, and its least.
const SIZE: f32 = 17.0;
const LEAST: f32 = 12.5;
/// The same for the small heads.
const HEAD: f32 = 13.0;
const HEAD_LEAST: f32 = 10.5;
/// The space between two lines, at a master 1080 high.
const GAP: f32 = 5.0;
/// A row's height in type sizes.
const ROW: f32 = 2.35;
/// The heads' faded ink, and that of second lines.
const FADED: Color = Color::srgb(0.353, 0.267, 0.149);
const SECOND: Color = Color::srgb(0.247, 0.176, 0.078);
/// A hairline under a head or a row.
const HAIR: Color = Color::srgba(0.235, 0.157, 0.039, 0.34);
/// How far a row's sign moves under the pointer, at a master 1080 high, and
/// in how many seconds.
const NUDGE: f32 = 3.0;
const NUDGE_IN: f32 = 0.12;

/// The written pages, and what they were written from.
#[derive(Component, Clone, PartialEq, Debug)]
pub(in crate::lobby) struct Pages {
    fit: Fit,
    lang: Lang,
    book: Book,
    face: Option<Handle<Image>>,
}

impl Pages {
    /// What stands on them.
    pub(super) const fn says(&self) -> &Book {
        &self.book
    }
}

/// One of the boxes of ink, for the tests to measure.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::lobby) enum Part {
    /// Whose book it is.
    Who,
    /// The left page's entries.
    Left,
    /// The right page.
    Right,
}

/// The sign at a row's end, and the row.
#[derive(Component)]
pub(super) struct Points {
    row: Entity,
    far: f32,
}

/// What pressing this line does now.
fn press_on(line: Line, book: &Book, state: &LobbyState, ways: &Ways) -> Option<Press> {
    use crate::lobby::header::{HeaderPress, NavTab, nav_press_for};
    use baylee_client_core::lobby::home::News;
    let way = |way: Option<super::places::Way>| way.and_then(|way| way(state).1);
    match line {
        Line::Waits if book.waits == Some(News::Draft) => {
            Some(Press::Draft(crate::lobby::drafting::Action::Open))
        }
        Line::Waits => Some(Press::Header(HeaderPress::Return)),
        Line::Choose => Some(Press::Play(crate::lobby::play::PlayPress::ChangeDeck)),
        Line::News => Some(Press::Hub(HubPress::Book(BookPress::News))),
        Line::Profile => way(ways.profile),
        Line::Games => nav_press_for(state, NavTab::Replays),
        Line::Decks => nav_press_for(state, NavTab::Decks),
        Line::Customize => ways
            .customize
            .is_some_and(|open| open(state))
            .then_some(Press::Hub(HubPress::Book(BookPress::Customize))),
        Line::Connect => Some(Press::Hub(HubPress::SignOut)),
    }
}

/// Everything the book is read from beside the lobby itself.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Sources<'w> {
    ways: Res<'w, Ways>,
    rank: Res<'w, super::Rank>,
    seals: Res<'w, Seals>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    portraits: Option<Res<'w, Portraits>>,
    staged: Option<Res<'w, Staged>>,
    server: Option<Res<'w, AssetServer>>,
    update: Option<Res<'w, UpdateNotice>>,
}

impl Sources<'_> {
    fn changed(&self) -> bool {
        self.rank.is_changed()
            || self.seals.is_changed()
            || self.prefs.as_ref().is_some_and(Res::is_changed)
            || self.portraits.as_ref().is_some_and(Res::is_changed)
            || self.staged.as_ref().is_some_and(Res::is_changed)
    }
}

/// Writes the pages when what they say changed, and takes them away with the
/// book.
pub(super) fn write(
    mut commands: Commands,
    home: Res<Home>,
    state: Res<LobbyState>,
    from: Sources,
    fonts: Option<Res<UiFonts>>,
    standing: Query<(Entity, &Pages)>,
    mut told: Local<Option<String>>,
) {
    let Some(fit) = home.fit.filter(|_| home.book) else {
        for (old, _) in &standing {
            commands.entity(old).try_despawn();
        }
        return;
    };
    // A download writes its progress there every frame; only the version
    // counts.
    let version = crate::lobby::header::version_news(from.update.as_deref()).map(Shown::version);
    let news = version != told.as_deref();
    let same = !(news || home.is_changed() || state.is_changed() || from.changed());
    if same && !standing.is_empty() {
        return;
    }
    if news {
        *told = version.map(str::to_owned);
    }
    let lang = state.lobby.lang();
    let staged = from
        .staged
        .as_deref()
        .filter(|staged| staged.book.is_some());
    let mut book = staged
        .and_then(|staged| staged.book.clone())
        .unwrap_or_else(|| {
            reads::book(
                &state,
                (from.rank.0.clone(), &from.seals, from.prefs.as_deref()),
                told.as_deref(),
            )
        });
    // A line laid out by hand is there for its looks and leads to the book
    // itself.
    let looks = staged.map(|_| Press::Hub(HubPress::Book(BookPress::Open)));
    let presses = Line::ALL.map(|line| press_on(line, &book, &state, &from.ways).or(looks));
    book.ways.retain(|line| presses[*line as usize].is_some());
    let face = match (staged.and_then(|staged| staged.face), &from.server) {
        (Some(path), Some(server)) => Some(server.load(path)),
        _ => from
            .portraits
            .as_deref()
            .and_then(|all| all.of(&crate::lobby::header::handle(&state)?)),
    };
    let next = Pages {
        fit,
        lang,
        book,
        face,
    };
    if standing.iter().next().is_some_and(|(_, old)| *old == next) {
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    for (old, _) in &standing {
        commands.entity(old).try_despawn();
    }
    let pen = Pen {
        fonts: &fonts,
        lang,
        u: fit.u,
        text: fit.size(SIZE, LEAST),
        head: fit.size(HEAD, HEAD_LEAST),
    };
    draw(&mut commands, &pen, next, &presses);
}

/// What the pages are written with.
struct Pen<'a> {
    fonts: &'a UiFonts,
    lang: Lang,
    u: f32,
    text: f32,
    head: f32,
}

type Presses = [Option<Press>; Line::ALL.len()];

fn draw(commands: &mut Commands, pen: &Pen, pages: Pages, presses: &Presses) {
    let root = commands
        .spawn((
            LobbyScreen,
            super::again::full(),
            // Over the painting and under every page's own sheets.
            super::scene::OVER_THE_PAINTING,
            Pickable::IGNORE,
        ))
        .id();
    let book = &pages.book;
    portrait::hang(commands, pen, root, &pages);
    let who = part(commands, pen, root, &pages.fit, Part::Who);
    owner(commands, pen, who, book);
    let left = part(commands, pen, root, &pages.fit, Part::Left);
    entries(commands, pen, left, book, presses);
    let right = part(commands, pen, root, &pages.fit, Part::Right);
    if book.connected {
        head(commands, pen, right, Phrase::BookGames);
        numbers(commands, pen, right, book);
        head(commands, pen, right, Phrase::BookMore);
    } else {
        head(commands, pen, right, Phrase::HomeNotConnected);
        plain(commands, pen, right, Phrase::BookAway.text(pen.lang));
        head(commands, pen, right, Phrase::BookHere);
    }
    for line in &book.ways {
        if let (Some(name), Some(press)) = (line.name(), presses[*line as usize]) {
            row(commands, pen, right, *line, name.text(pen.lang), press);
        }
    }
    commands.entity(root).insert(pages);
}

/// A box on one of the pages, filled from above.
fn part(commands: &mut Commands, pen: &Pen, root: Entity, fit: &Fit, which: Part) -> Entity {
    let area = fit.area(match which {
        Part::Who => says::WHO,
        Part::Left => says::LEFT,
        Part::Right => says::RIGHT,
    });
    commands
        .spawn((
            which,
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                height: px(area.height()),
                flex_direction: FlexDirection::Column,
                row_gap: px(GAP * pen.u),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The name, what stands under it, and the rank.
fn owner(commands: &mut Commands, pen: &Pen, who: Entity, book: &Book) {
    one_line(commands, pen, who, Face::Name, &book.name, 1.75, INK);
    let under = if book.connected {
        book.tag.clone().unwrap_or_default()
    } else {
        Phrase::HomeNotConnected.text(pen.lang).to_owned()
    };
    if !under.is_empty() {
        one_line(commands, pen, who, Face::Slant, &under, 1.0, SECOND);
    }
    if let Some(rank) = &book.rank {
        let line = across(commands, who, pen.text * 0.35);
        commands.spawn((
            ChildOf(line),
            words(
                pen.fonts,
                Face::Sign,
                super::words::SHIELD,
                pen.text * 0.85,
                super::words::SEPIA,
            ),
        ));
        commands.spawn((
            ChildOf(line),
            words(pen.fonts, Face::Name, rank, pen.text * 1.2, INK),
        ));
    }
}

/// The left page's entries.
fn entries(commands: &mut Commands, pen: &Pen, left: Entity, book: &Book, presses: &Presses) {
    if let (Some(news), Some(press)) = (&book.waits, presses[Line::Waits as usize]) {
        head(commands, pen, left, Phrase::BookLeftOff);
        let text = format!("{} \u{203a}", news.text(pen.lang));
        link(commands, pen, left, Line::Waits, (&text, RED), press);
    }
    head(commands, pen, left, Phrase::BookDeck);
    if let Some(deck) = &book.deck {
        let line = across(commands, left, 0.0);
        let name = commands
            .spawn((
                ChildOf(line),
                Node {
                    flex_shrink: 1.0,
                    min_width: px(0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.spawn((
            ChildOf(name),
            words(pen.fonts, Face::Name, &deck.name, pen.text * 1.2, INK),
            ElideText::new(deck.name.clone()),
        ));
        if !deck.format.is_empty() {
            let format = format!(" \u{b7} {}", deck.format);
            commands.spawn((
                ChildOf(line),
                words(pen.fonts, Face::Slant, &format, pen.text, SECOND),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        }
    }
    if let Some(press) = presses[Line::Choose as usize] {
        let text = if book.deck.is_some() {
            Phrase::PlayChangeDeck
        } else {
            Phrase::ChooseDeck
        };
        let text = text.text(pen.lang);
        link(commands, pen, left, Line::Choose, (text, INK), press);
    }
    if let (Some(news), Some(press)) = (&book.news, presses[Line::News as usize]) {
        head(commands, pen, left, Phrase::UpdateWhatsNew);
        link(commands, pen, left, Line::News, (news, INK), press);
    }
    if !book.connected {
        head(commands, pen, left, Phrase::UpdateWhatsNew);
        plain(commands, pen, left, Phrase::BookOffline.text(pen.lang));
    }
    if !book.seals.is_empty() {
        head(commands, pen, left, Phrase::BookHonours);
        let line = across(commands, left, pen.text * 0.5);
        for seal in &book.seals {
            wax(commands, pen, line, *seal);
        }
    }
}

/// A node that lays things beside each other.
fn across(commands: &mut Commands, parent: Entity, gap: f32) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// One line that is cut where its box ends.
fn one_line(
    commands: &mut Commands,
    pen: &Pen,
    parent: Entity,
    face: Face,
    text: &str,
    scale: f32,
    ink: Color,
) {
    let cut = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: percent(100),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(cut),
        words(pen.fonts, face, text, pen.text * scale, ink),
        ElideText::new(text.to_owned()),
    ));
}

/// Running text.
fn plain(commands: &mut Commands, pen: &Pen, parent: Entity, text: &str) {
    commands.spawn((
        ChildOf(parent),
        Text::new(text),
        font_of(pen.fonts, Face::Plain, text, pen.text),
        TextColor(INK),
        Pickable::IGNORE,
    ));
}

/// A small head with a hairline under it.
fn head(commands: &mut Commands, pen: &Pen, parent: Entity, what: Phrase) {
    let text = what.text(pen.lang).to_uppercase();
    let line = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: percent(100),
                margin: UiRect::top(px(GAP * pen.u)),
                padding: UiRect::bottom(px(pen.head * 0.15)),
                border: UiRect::bottom(px(1.0)),
                ..default()
            },
            BorderColor::all(HAIR),
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(line),
        words(pen.fonts, Face::Head, &text, pen.head, FADED),
        LetterSpacing::Px(pen.head * 0.08),
    ));
}

/// What can be pressed: the ink round it where the keys are, and the wash
/// under the pointer.
fn pressed(line: Line, press: Press, rest: BorderColor) -> impl Bundle {
    (
        press,
        Stop::new(orders::BOOK.name, line.id()),
        Inked(rest),
        rest,
        Hovered::default(),
        BackgroundColor(Color::NONE),
        Feel::tinting_to(Color::NONE, TOUCHED),
        Pickable::default(),
    )
}

/// A line of the left page that leads somewhere.
fn link(
    commands: &mut Commands,
    pen: &Pen,
    parent: Entity,
    line: Line,
    (text, ink): (&str, Color),
    press: Press,
) {
    let side = pen.text * 0.35;
    let node = commands
        .spawn((
            ChildOf(parent),
            Node {
                align_self: AlignSelf::Start,
                max_width: percent(100),
                // The ink's frame stands off the words, and the words on the
                // page's own edge.
                margin: UiRect::left(px(-side - 1.0)),
                padding: UiRect::axes(px(side), px(pen.text * 0.12)),
                border: UiRect::all(px(1.0)),
                ..default()
            },
            pressed(line, press, BorderColor::DEFAULT),
        ))
        .id();
    let face = if line == Line::Waits {
        Face::Name
    } else {
        Face::Plain
    };
    let under = commands
        .spawn((
            ChildOf(node),
            Node {
                border: UiRect::bottom(px(1.0)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            BorderColor::all(ink.with_alpha(0.4)),
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(under),
        words(pen.fonts, face, text, pen.text, ink),
        ElideText::new(text.to_owned()),
    ));
}

/// A way on: its name, a red sign at the end, and a hairline under both.
fn row(commands: &mut Commands, pen: &Pen, parent: Entity, line: Line, text: &str, press: Press) {
    let side = pen.text * 0.35;
    let row = commands
        .spawn((
            ChildOf(parent),
            Node {
                height: px(pen.text * ROW),
                flex_shrink: 0.0,
                margin: UiRect::horizontal(px(-side)),
                padding: UiRect::horizontal(px(side - 1.0)),
                border: UiRect::all(px(1.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            pressed(
                line,
                press,
                BorderColor {
                    bottom: HAIR,
                    ..BorderColor::DEFAULT
                },
            ),
        ))
        .id();
    commands.spawn((
        ChildOf(row),
        words(pen.fonts, Face::Name, text, pen.text * 1.12, INK),
    ));
    commands.spawn((
        ChildOf(row),
        words(pen.fonts, Face::Name, "\u{203a}", pen.text * 1.12, RED),
        UiTransform::default(),
        Points {
            row,
            far: NUDGE * pen.u.max(0.7),
        },
    ));
}

/// Three numbers, as large as they matter.
fn numbers(commands: &mut Commands, pen: &Pen, parent: Entity, book: &Book) {
    let Some(record) = book.record else {
        plain(
            commands,
            pen,
            parent,
            Phrase::ShellProfileNoGames.text(pen.lang),
        );
        return;
    };
    let line = across(commands, parent, pen.text * 2.2);
    for (number, what) in [
        (record.games, Phrase::ShellProfileGames),
        (record.won, Phrase::BookWon),
        (record.streak, Phrase::ShellProfileStreak),
    ] {
        let column = commands
            .spawn((
                ChildOf(line),
                Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let number = baylee_client_core::cachefill::words::grouped(pen.lang, number);
        commands.spawn((
            ChildOf(column),
            words(pen.fonts, Face::Name, &number, pen.text * 2.2, INK),
        ));
        commands.spawn((
            ChildOf(column),
            words(
                pen.fonts,
                Face::Slant,
                what.text(pen.lang),
                pen.text,
                SECOND,
            ),
        ));
    }
}

/// A seal of wax with its number, and what it is for.
fn wax(commands: &mut Commands, pen: &Pen, parent: Entity, seal: Seal) {
    use baylee_client_core::challenges::api::Tier;
    let (light, dark, ink) = match seal.tier {
        Tier::Bronze => ((0.827, 0.541, 0.319), (0.478, 0.267, 0.125), LIGHT_WAX),
        Tier::Silver => ((0.875, 0.890, 0.902), (0.545, 0.576, 0.604), INK),
        Tier::Gold => ((0.906, 0.780, 0.408), (0.604, 0.455, 0.125), INK),
        Tier::Platinum => ((0.784, 0.898, 0.878), (0.424, 0.580, 0.565), INK),
        Tier::Obsidian => ((0.353, 0.319, 0.388), (0.086, 0.071, 0.110), LIGHT_WAX),
    };
    let tone = |(r, g, b)| Color::srgb(r, g, b);
    let across = pen.text * 1.9;
    let disc = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: px(across),
                height: px(across),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundGradient::from(RadialGradient::new(
                UiPosition::anchor(Vec2::new(-0.15, -0.2)),
                RadialGradientShape::FarthestCorner,
                vec![ColorStop::auto(tone(light)), ColorStop::auto(tone(dark))],
            )),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0),
                px(pen.u.max(0.7)),
                px(0),
                px(2.0 * pen.u.max(0.7)),
            ),
            Pickable::IGNORE,
        ))
        .id();
    let count = if seal.count > 999 {
        "999+".to_owned()
    } else {
        seal.count.to_string()
    };
    commands.spawn((
        ChildOf(disc),
        words(pen.fonts, Face::Head, &count, pen.text * 0.8, ink),
    ));
    commands.spawn((
        ChildOf(parent),
        words(
            pen.fonts,
            Face::Slant,
            seal.of.name().text(pen.lang),
            pen.text,
            SECOND,
        ),
    ));
}

/// The number on dark wax.
const LIGHT_WAX: Color = Color::srgb(1.0, 0.945, 0.835);

/// Moves the sign at a row's end while the row is under the pointer or the
/// keys.
pub(super) fn point(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    rows: Query<&Hovered>,
    mut signs: Query<(&Points, &mut UiTransform)>,
) {
    let keyed = visible
        .is_some_and(|v| v.0)
        .then(|| focus.and_then(|focus| focus.get()))
        .flatten();
    let still = ReduceMotion::on(reduce.as_deref());
    for (sign, mut at) in &mut signs {
        let hot = keyed == Some(sign.row) || rows.get(sign.row).is_ok_and(Hovered::get);
        let to = if hot && !still { sign.far } else { 0.0 };
        let Val::Px(now) = at.translation.x else {
            continue;
        };
        let step = sign.far * time.delta_secs() / NUDGE_IN;
        let next = if still {
            to
        } else {
            now + (to - now).clamp(-step, step)
        };
        at.set_if_neq(UiTransform::from_translation(Val2::px(next, 0.0)));
    }
}

#[cfg(test)]
mod tests;
