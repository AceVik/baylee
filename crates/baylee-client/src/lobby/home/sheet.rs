//! The sheet of open tables on Play's step: a paper on the close table, a
//! line for each table that waits for players.
//!
//! It is written again only when what it says or where it lies changes, so
//! that the list keeps its place while the lobby around it is drawn anew.

use super::paper::Papers;
use super::words::{Face, INK, font_of};
use super::{Home, Staged};
use crate::ambience::Feel;
use crate::hud::{UiFonts, glyph};
use crate::lobby::play::PlayPress;
use crate::lobby::{LobbyScreen, LobbyState, Press, orders};
use crate::shellkit::focus::{OwnArrows, Stop};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::step::{self, Leads, SHEET, SHEET_LOW, Waiting};
use baylee_client_core::lobby::home::{Area, Fit};
use baylee_client_kit::elide::ElideText;
use baylee_client_kit::scroll::WheelScrolls;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

/// The room of the sentence for no table: two lines, in type sizes.
const NOBODY: f32 = 2.7;
/// How far it lies from straight, in degrees.
const TURN: f32 = -0.4;
/// A line under the pointer.
pub(super) const TOUCHED: Color = Color::srgba(0.36, 0.22, 0.06, 0.14);
/// Between two lines.
const RULE: Color = Color::srgba(0.36, 0.22, 0.06, 0.22);
/// The small plate at a line's end.
const BRASS: [Color; 2] = [
    Color::srgb(0.886, 0.761, 0.439),
    Color::srgb(0.690, 0.522, 0.208),
];
const BRASS_EDGE: Color = Color::srgb(0.420, 0.294, 0.094);

/// The sheet, and what it was written from.
#[derive(Component, Clone, PartialEq, Debug)]
pub(in crate::lobby) struct Sheet {
    fit: Fit,
    lang: Lang,
    lines: Vec<Waiting>,
}

/// The lines, and how high one is.
#[derive(Component, Clone, Copy, Debug)]
pub(in crate::lobby) struct Lines {
    pitch: f32,
    seen: usize,
    count: usize,
}

/// The words that say how many lines lie below.
#[derive(Component)]
pub(super) struct More(Lang);

/// The measures of a sheet in one window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Measures {
    /// Where its left edge, its upper edge and its right one lie, and the
    /// furthest its lower edge goes.
    pub(super) area: Area,
    /// A line's height.
    pub(super) pitch: f32,
    /// How many lines are seen at once.
    pub(super) seen: usize,
    /// Its margin.
    pub(super) margin: f32,
    /// The head's height, and the foot's of one line.
    pub(super) head: f32,
    pub(super) foot: f32,
    /// The type size.
    pub(super) text: f32,
}

impl Measures {
    pub(super) fn of(fit: &Fit) -> Self {
        let low = fit.window.1 < 900.0;
        let foot = if low { SHEET_LOW } else { SHEET.y1 };
        let area = fit.area(Area::of(SHEET.x0, SHEET.y0, SHEET.x1, foot));
        Self {
            area,
            pitch: (46.0 * fit.u).max(40.0),
            seen: if low { 4 } else { 6 },
            margin: (16.0 * fit.u).max(12.0),
            head: (30.0 * fit.u).max(24.0),
            foot: (24.0 * fit.u).max(20.0),
            text: fit.size(15.0, 12.5),
        }
    }

    /// How high the sheet is with this many lines.
    pub(super) fn high(&self, lines: usize) -> f32 {
        let list = if lines == 0 {
            self.text * NOBODY
        } else {
            self.pitch * self.shown(lines)
        };
        let more = if lines > self.seen { self.foot } else { 0.0 };
        self.margin * 1.5 + self.head + list + more + self.foot
    }

    #[allow(clippy::cast_precision_loss)] // six at most
    fn shown(&self, lines: usize) -> f32 {
        lines.min(self.seen) as f32
    }
}

/// Whether the tables are listed for this player at all: the same question
/// today's page asks.
fn listed(home: &Home, state: &LobbyState) -> Option<Fit> {
    home.fit
        .filter(|_| home.step && state.can_play_online() && !state.lobby.offline())
}

/// Whether a friend opened this table.
fn friend(
    host: Option<&crate::social::SocialHost>,
    game: &baylee_client_core::lobby::GameSummary,
) -> bool {
    let contacts = host
        .and_then(|host| host.machine())
        .map(baylee_client_core::social::Social::contacts);
    contacts
        .zip(game.host.as_deref())
        .is_some_and(|(contacts, host)| !game.host_guest && contacts.is_friend(host))
}

/// Writes the sheet when what it says changed, and takes it away with the
/// step.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn write(
    mut commands: Commands,
    home: Res<Home>,
    state: Res<LobbyState>,
    social: Option<Res<crate::social::SocialHost>>,
    staged: Option<Res<Staged>>,
    fonts: Option<Res<UiFonts>>,
    papers: Option<Res<Papers>>,
    standing: Query<(Entity, &Sheet)>,
    lists: Query<&ScrollPosition, With<Lines>>,
) {
    let known = social.as_ref().is_some_and(Res::is_changed)
        || staged.as_ref().is_some_and(Res::is_changed);
    let staged = staged.as_ref().and_then(|staged| staged.sheet.as_ref());
    if !(home.is_changed() || state.is_changed() || known || standing.is_empty()) {
        return;
    }
    let place = match staged {
        Some(_) => home.fit.filter(|_| home.step),
        None => listed(&home, &state),
    };
    let next = place.map(|fit| {
        let lang = state.lobby.lang();
        let lines = staged.cloned().unwrap_or_else(|| {
            step::waiting(
                state.lobby.games(),
                &[],
                |game| friend(social.as_deref(), game),
                lang,
            )
        });
        Sheet { fit, lang, lines }
    });
    let old = standing.iter().next();
    if old.map(|(_, sheet)| sheet) == next.as_ref() {
        return;
    }
    let (Some(fonts), Some(sheet)) = (fonts, next) else {
        for (old, _) in &standing {
            commands.entity(old).try_despawn();
        }
        return;
    };
    let at = lists.iter().next().map_or(0.0, |list| list.0.y);
    for (old, _) in &standing {
        commands.entity(old).try_despawn();
    }
    draw(&mut commands, &fonts, sheet, papers.as_deref(), at);
}

pub(super) fn words(fonts: &UiFonts, face: Face, text: &str, size: f32, ink: Color) -> impl Bundle {
    (
        Text::new(text),
        font_of(fonts, face, text, size),
        TextLayout::no_wrap(),
        TextColor(ink),
        Pickable::IGNORE,
    )
}

fn draw(
    commands: &mut Commands,
    fonts: &UiFonts,
    sheet: Sheet,
    papers: Option<&Papers>,
    scrolled: f32,
) {
    let m = Measures::of(&sheet.fit);
    let lang = sheet.lang;
    let count = sheet.lines.len();
    let paper = commands
        .spawn((
            LobbyScreen,
            Node {
                position_type: PositionType::Absolute,
                left: px(m.area.x0),
                top: px(m.area.y0),
                width: px(m.area.width()),
                height: px(m.high(count)),
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(px(0), px(0), px(m.margin * 0.75), px(m.margin * 0.75)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(TURN)),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.62),
                px(0),
                px(5.0 * sheet.fit.u),
                px(0),
                px(16.0 * sheet.fit.u),
            ),
            // Over the painting and under every page's own sheets.
            super::scene::OVER_THE_PAINTING,
            Pickable::default(),
        ))
        .id();
    if let Some(papers) = papers {
        commands.spawn((ChildOf(paper), papers.ground(1.0)));
        commands.spawn((ChildOf(paper), papers.grain()));
    }
    head(commands, fonts, paper, &m, lang, count);
    if count == 0 {
        nobody(commands, fonts, paper, &m, lang);
    } else {
        let list = commands
            .spawn((
                ChildOf(paper),
                Lines {
                    pitch: m.pitch,
                    seen: m.seen,
                    count,
                },
                Node {
                    flex_direction: FlexDirection::Column,
                    height: px(m.pitch * m.shown(count)),
                    flex_shrink: 0.0,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition(Vec2::new(0.0, scrolled)),
                WheelScrolls,
                Pickable::default(),
            ))
            .id();
        for (i, line) in sheet.lines.iter().enumerate() {
            row(commands, fonts, list, &m, lang, i, line);
        }
    }
    if count > m.seen {
        let foot = foot(commands, paper, &m);
        commands.spawn((
            ChildOf(foot),
            More(lang),
            words(
                fonts,
                Face::Slant,
                &below(count - m.seen, lang),
                m.text * 0.92,
                INK,
            ),
        ));
    }
    let all = foot(commands, paper, &m);
    let text = format!("{} \u{203a}", Phrase::StepAll.text(lang));
    commands.entity(all).insert((
        Press::Play(PlayPress::AllTables),
        Stop::new(orders::STEP.name, "all"),
        Inked(BorderColor::DEFAULT),
        BorderColor::DEFAULT,
        Pickable::default(),
        BackgroundColor(Color::NONE),
        Feel::tinting_to(Color::NONE, TOUCHED),
    ));
    commands.spawn((
        ChildOf(all),
        words(fonts, Face::Slant, &text, m.text * 0.92, INK),
    ));
    commands.entity(paper).insert(sheet);
}

/// What the sheet says while no table waits.
fn nobody(commands: &mut Commands, fonts: &UiFonts, paper: Entity, m: &Measures, lang: Lang) {
    let text = Phrase::StepNobody.text(lang);
    commands.spawn((
        ChildOf(paper),
        Node {
            margin: UiRect::horizontal(px(m.margin)),
            height: px(m.text * NOBODY),
            ..default()
        },
        Text::new(text),
        font_of(fonts, Face::Slant, text, m.text),
        TextColor(INK),
        Pickable::IGNORE,
    ));
}

fn head(
    commands: &mut Commands,
    fonts: &UiFonts,
    paper: Entity,
    m: &Measures,
    lang: Lang,
    count: usize,
) {
    let head = commands
        .spawn((
            ChildOf(paper),
            Node {
                height: px(m.head),
                flex_shrink: 0.0,
                margin: UiRect::horizontal(px(m.margin)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = Phrase::DiscoveryWaiting.text(lang);
    commands.spawn((
        ChildOf(head),
        words(fonts, Face::Name, title, m.text * 1.12, INK),
    ));
    if count > 0 {
        let waiting = Phrase::StepWaiting.fill_count(lang, count, &[]);
        commands.spawn((
            ChildOf(head),
            words(fonts, Face::Slant, &waiting, m.text, INK),
        ));
    }
}

/// A quiet line under the list.
fn foot(commands: &mut Commands, paper: Entity, m: &Measures) -> Entity {
    commands
        .spawn((
            ChildOf(paper),
            Node {
                height: px(m.foot),
                flex_shrink: 0.0,
                padding: UiRect::horizontal(px(m.margin)),
                border: UiRect::all(px(1.0)),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// One table. The whole line is the press.
fn row(
    commands: &mut Commands,
    fonts: &UiFonts,
    list: Entity,
    m: &Measures,
    lang: Lang,
    at: usize,
    line: &Waiting,
) {
    let press = match line.to {
        Leads::Table(index) => Press::Play(PlayPress::Join(index)),
        Leads::Draft(_) => Press::Draft(crate::lobby::drafting::Action::Open),
    };
    let row = commands
        .spawn((
            ChildOf(list),
            press,
            Stop::item(
                orders::STEP.name,
                "open",
                u8::try_from(at).unwrap_or(u8::MAX),
            ),
            OwnArrows,
            Inked(BorderColor {
                top: RULE,
                ..BorderColor::DEFAULT
            }),
            Node {
                height: px(m.pitch),
                flex_shrink: 0.0,
                padding: UiRect::horizontal(px(m.margin)),
                column_gap: px(m.margin * 0.6),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.0)),
                ..default()
            },
            BorderColor::DEFAULT,
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, TOUCHED),
            Pickable::default(),
        ))
        .id();
    let what = commands
        .spawn((
            ChildOf(row),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (face, text, size) in [
        (Face::Name, &line.name, m.text),
        (Face::Slant, &line.facts, m.text * 0.92),
    ] {
        let cut = commands
            .spawn((
                ChildOf(what),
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
            words(fonts, face, text, size, INK),
            ElideText::new(text.clone()),
        ));
    }
    if line.locked {
        let lock = glyph::LOCK.to_string();
        commands.spawn((
            ChildOf(row),
            words(fonts, Face::Sign, &lock, m.text * 0.85, INK),
        ));
    }
    plate(commands, fonts, row, m, lang);
}

/// The brass plate at a line's end that says what the press does.
fn plate(commands: &mut Commands, fonts: &UiFonts, row: Entity, m: &Measures, lang: Lang) {
    let plate = commands
        .spawn((
            ChildOf(row),
            Node {
                flex_shrink: 0.0,
                padding: UiRect::axes(px(m.text * 0.7), px(m.text * 0.22)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::auto(BRASS[0]),
                ColorStop::auto(BRASS[1]),
            ])),
            BorderColor::all(BRASS_EDGE),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.35),
                px(0),
                px(1.0),
                px(0),
                px(2.0),
            ),
            Pickable::IGNORE,
        ))
        .id();
    let sit = Phrase::StepSit.text(lang);
    commands.spawn((
        ChildOf(plate),
        words(fonts, Face::Name, sit, m.text * 0.92, INK),
    ));
}

/// What the last line says with this many lines below it.
fn below(more: usize, lang: Lang) -> String {
    if more == 0 {
        return String::new();
    }
    Phrase::StepMore.fill_count(lang, more, &[])
}

/// How many lines lie below what is seen, this far down.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a line's number
fn left_below(lines: Lines, scrolled: f32) -> usize {
    let passed = (scrolled / lines.pitch).round().max(0.0) as usize;
    lines.count.saturating_sub(passed + lines.seen)
}

/// Says how many lines lie below while the list is scrolled.
pub(super) fn count_below(
    lists: Query<(&Lines, &ScrollPosition), Changed<ScrollPosition>>,
    mut words: Query<(&More, &mut Text)>,
) {
    let Some((lines, at)) = lists.iter().next() else {
        return;
    };
    for (more, mut text) in &mut words {
        let next = below(left_below(*lines, at.0.y), more.0);
        if text.0 != next {
            text.0 = next;
        }
    }
}

/// A stop on the paper: where the keys are is drawn round it in ink, never as
/// the kit's bright ring. It holds the lines that stand there at rest.
#[derive(Component, Clone, Copy)]
pub(super) struct Inked(pub(super) BorderColor);

/// Draws the ink where the keys are, and darkens a line's own hairline under
/// the pointer.
#[allow(clippy::type_complexity)] // one query, and what is new to it
pub(super) fn ink(
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    mut stops: Query<(Entity, &Inked, Option<&Hovered>, &mut BorderColor)>,
    new: Query<(), (With<Inked>, Or<(Added<Inked>, Changed<Hovered>)>)>,
) {
    let (Some(focus), Some(visible)) = (focus, visible) else {
        return;
    };
    if !(focus.is_changed() || visible.is_changed() || !new.is_empty()) {
        return;
    }
    for (entity, rest, hovered, mut edge) in &mut stops {
        let mut next = rest.0;
        if visible.0 && focus.get() == Some(entity) {
            next = BorderColor::all(INK);
        } else if hovered.is_some_and(Hovered::get) {
            for side in [
                &mut next.top,
                &mut next.right,
                &mut next.bottom,
                &mut next.left,
            ] {
                if side.alpha() > 0.0 {
                    *side = INK;
                }
            }
        }
        edge.set_if_neq(next);
    }
}

/// Brings the line the keys are on into view.
#[allow(clippy::cast_precision_loss)] // a line's number
pub(super) fn reveal(
    focus: Option<Res<InputFocus>>,
    stops: Query<&Stop>,
    mut lists: Query<(&Lines, &mut ScrollPosition)>,
) {
    let Some(focus) = focus.filter(DetectChanges::is_changed) else {
        return;
    };
    let Some(stop) = focus.get().and_then(|at| stops.get(at).ok()) else {
        return;
    };
    if stop.table != orders::STEP.name || stop.id != "open" {
        return;
    }
    for (lines, mut at) in &mut lists {
        let top = f32::from(stop.item) * lines.pitch;
        let last = top - lines.pitch * (lines.seen as f32 - 1.0);
        let next = at.0.y.clamp(last.max(0.0), top.max(last.max(0.0)));
        if (next - at.0.y).abs() > 0.5 {
            at.0.y = next;
        }
    }
}

#[cfg(test)]
mod tests;
