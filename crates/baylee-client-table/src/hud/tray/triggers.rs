//! The dialog in which a player sorts their own triggers.
//!
//! It is a surface of its own and not the zone dialog's list: a rail of
//! places runs down the left, each trigger is a card row beside its place,
//! and what the order leads to runs down the right. The head and the foot
//! stand still while the rows between them scroll, and the whole folds to a
//! slim bar so the table behind it can be looked at.
//!
//! Nothing here decides anything `triggerorder` did not: every control is a
//! [`TriggerPress`], and [`press`] hands it to [`crate::triggersheet`].

use super::rows::spawn_thumb;
use super::{BrowseRow, CardTextures, FaceCtx, GridCtx, TrayCard, TrayScroll, UiCards, UiFonts};
use crate::ambience::Feel;
use crate::hud::{Hint, TrayBand, TrayPanel, btn_radius, icon_tf, palette, tf, tf_bold};
use crate::ui_button::UiButton;
use baylee_client_core::arrange::{Arrangement, Row};
use baylee_client_core::browser::Placement;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::triggerorder::rule::Reach;
use baylee_client_core::triggerorder::sheet::{MANY, Page, Sheet};
use baylee_client_core::triggerorder::ways::Way;
use baylee_core::ids::ObjectId;
use bevy::prelude::*;

pub mod drag;
pub mod foot;
pub mod ghosts;
pub mod head;
mod lines;
mod outlook;
mod pages;
pub mod row;

/// One control of the sheet.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TriggerPress {
    /// One step earlier, or later.
    Step {
        /// The trigger.
        object: ObjectId,
        /// Towards the end of the list.
        later: bool,
    },
    /// Places these twins one by one, or together again.
    Split(u32),
    /// A quick order.
    Way(Way),
    /// Back one change, or forward again.
    Undo {
        /// Forward.
        again: bool,
    },
    /// The triggers of one ability as one row, or apart again.
    Group,
    /// Down to the bar, or up again.
    Fold,
    /// The counts of this device.
    Counts,
    /// The keys.
    Keys,
    /// Never asked where the order makes no difference, or asked again.
    SkipSame,
    /// Forgets those counts.
    Forget,
    /// How far the answer reaches.
    Reach(Reach),
}

/// A row of the sheet, for whatever moves it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TriggerRow {
    /// The first of its triggers.
    pub object: ObjectId,
}

/// The time left, in the sheet's head. Written in place by [`tell_the_time`].
#[derive(Component)]
pub struct TriggerClock;

/// What becomes of the question then, in this language: the first line of it,
/// or the second, which says that the player loses.
#[derive(Component)]
pub struct TriggerAtZero(Lang, usize);

/// The clock and what stands beside it, or `under` it where there is little
/// room. Two lines are beside it everywhere: three would not fit.
#[derive(Component)]
pub struct TriggerClockLine {
    under: bool,
}

/// The part of the sheet between its head and its foot.
#[derive(Component)]
pub struct TriggerBody;

/// What a press on `control` does. A control of a sheet that is gone does
/// nothing.
pub fn press(duel: &mut crate::Duel, control: TriggerPress) {
    use crate::triggersheet as sorting;
    if !sorting::stands(duel) {
        return;
    }
    match control {
        TriggerPress::Step { object, later } => {
            sorting::step(duel, object, later);
        }
        TriggerPress::Split(twin) => {
            if let Some(sheet) = duel.trigger_sheet.as_mut() {
                sheet.toggle_split(twin);
            }
        }
        TriggerPress::Way(way) => {
            sorting::go(duel, way);
        }
        TriggerPress::Undo { again } => {
            sorting::undo(duel, again);
        }
        TriggerPress::Group => {
            sorting::group(duel);
        }
        TriggerPress::Fold => {
            duel.toggle_the_sheet();
        }
        TriggerPress::Counts | TriggerPress::Keys => {
            let page = if control == TriggerPress::Keys {
                Page::Keys
            } else {
                Page::Counts
            };
            if let Some(sheet) = duel.trigger_sheet.as_mut() {
                sheet.desk.page = if sheet.desk.page == page {
                    Page::Rows
                } else {
                    page
                };
            }
        }
        TriggerPress::SkipSame => {
            if let Some(sheet) = duel.trigger_sheet.as_mut() {
                sheet.desk.skips_same = !sheet.desk.skips_same;
                duel.triggers.skips_same = Some(sheet.desk.skips_same);
            }
        }
        TriggerPress::Forget => {
            duel.triggers.change(|book| {
                book.forget_counts();
                true
            });
            if let Some(sheet) = duel.trigger_sheet.as_mut() {
                sheet.forget_counts();
            }
        }
        TriggerPress::Reach(reach) => {
            sorting::choose_reach(duel, reach);
        }
    }
}

// ---- the look -------------------------------------------------------------

/// The quieter ink: a name for a number, a trigger's condition.
const SOFT: Color = Color::srgb(0.66, 0.71, 0.78);
/// The ground of a card row, over the panel's glass.
const PLATE: Color = Color::srgba(0.60, 0.72, 0.84, 0.07);
/// The ground under a row in the player's hand.
const CARRIED: Color = Color::srgb(0.055, 0.07, 0.10);
/// A card row in the player's hand: it covers what it passes over.
const LIFTED: Color = Color::srgb(0.17, 0.21, 0.26);
/// What loses the game, and nothing else.
const RED: Color = Color::srgb(0.878, 0.396, 0.353);
/// The line round a row.
const EDGE: Color = Color::srgba(0.66, 0.71, 0.78, 0.24);
/// A control at rest.
const KEY: Color = Color::srgba(0.60, 0.72, 0.84, 0.10);
/// The same under the pointer.
const KEY_LIT: Color = Color::srgba(0.60, 0.72, 0.84, 0.24);
/// A lit control under the pointer.
const KEY_BRIGHT: Color = Color::srgba(0.60, 0.72, 0.84, 0.34);
/// Room between the panel's edge and what stands in it.
const SIDE: f32 = 16.0;
/// Room between two things in a row.
const GAP: f32 = 10.0;
/// The panel's widest.
const WIDEST: f32 = 780.0;
/// Room kept to the window's edges.
const CLEAR: f32 = 12.0;
/// Below this window height the sheet takes all of it, and its head and foot
/// are one line each.
const SHORT: f32 = 560.0;
/// The height of a roomy row whose sentence runs to three lines, and of the
/// head, the foot and the two ends of the rail together.
const ROOMY: f32 = 112.0;
const BARS: f32 = 236.0;
/// The narrowest bar the sheet folds to.
const FOLDED: f32 = 560.0;
/// Below this width the forecast leaves out what is said elsewhere.
const NARROW: f32 = 620.0;

/// The fonts, and how much larger than at a desk everything is drawn.
#[derive(Clone, Copy)]
struct Pen<'a> {
    fonts: &'a UiFonts,
    zoom: f32,
}

impl Drawn<'_> {
    const fn pen(&self, look: Look) -> Pen<'_> {
        Pen {
            fonts: self.grid.fonts,
            zoom: look.zoom,
        }
    }
}

/// How the sheet is measured this time.
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent measures of the room
pub(super) struct Look {
    /// The panel's width, in the sheet's own measure.
    width: f32,
    /// How much larger than at a desk everything is drawn. A canvas laid out
    /// for a desk is shrunk onto a phone, and the sheet is a phone's whole
    /// screen: it takes the room back.
    zoom: f32,
    /// A finger presses here.
    touch: bool,
    /// The side of a target 44 points wide, in the sheet's own measure.
    finger: f32,
    /// Rows stand close together.
    close: bool,
    /// There are many of them, so each says only what it does.
    dense: bool,
    /// The window is too low for two-line bars.
    short: bool,
    /// The panel is too narrow for names in the forecast.
    narrow: bool,
    /// Some row stands for several copies, so each keeps room for the mark
    /// that splits them.
    twins: bool,
    /// The width of what a row leads to: its widest entry's.
    outlook: f32,
}

impl Look {
    fn of(
        (width, height): (f32, f32),
        window: Vec2,
        (zoom, ui): (f32, f32),
        touch: bool,
        rows: usize,
    ) -> Self {
        let short = window.y < SHORT;
        let (width, height) = (width / zoom, height / zoom);
        Self {
            width,
            zoom,
            finger: if super::FINGER.get().phone {
                crate::shellkit::phone::CONTROL / zoom
            } else {
                44.0 / (zoom * ui.max(0.1))
            },
            touch,
            // Rows that would only just not fit stand close, and all are seen.
            #[allow(clippy::cast_precision_loss)] // a handful of rows
            close: rows >= MANY || short || rows as f32 * ROOMY + BARS > height,
            dense: rows >= MANY,
            short,
            narrow: width < NARROW,
            twins: false,
            outlook: 0.0,
        }
    }

    /// A length on the sheet.
    fn px(self, length: impl Into<f64>) -> Val {
        #[allow(clippy::cast_possible_truncation)] // a handful of pixels
        let length = length.into() as f32;
        Val::Px(length * self.zoom)
    }

    /// The side of a control.
    const fn key(self) -> f32 {
        if self.touch { self.finger } else { 30.0 }
    }

    /// The width of a row's picture.
    const fn picture(self) -> f32 {
        if self.close { 34.0 } else { 58.0 }
    }

    /// The width of the rail of places.
    const fn rail(self) -> f32 {
        if self.close { 28.0 } else { 34.0 }
    }

    const fn name(self) -> f32 {
        if self.close { 13.0 } else { 15.0 }
    }

    const fn words(self) -> f32 {
        if self.close { 11.5 } else { 12.5 }
    }
}

/// Where the sheet stands in a band this large: in the middle, as wide as it
/// may be. Its height is what its rows need, up to the band's.
pub(super) fn placement(band: (f32, f32), size: Size) -> Placement {
    // A phone's whole width: its foot is one line.
    let widest = if size.low { band.0 } else { WIDEST * size.zoom };
    let (clear, top) = if super::FINGER.get().phone {
        (crate::shellkit::phone::EDGE, 0.0)
    } else {
        (CLEAR, CLEAR)
    };
    let width = (band.0 - 2.0 * clear).clamp(Placement::MIN_W.min(band.0), widest);
    Placement {
        left: ((band.0 - width) / 2.0).max(0.0),
        top,
        width,
        height: (band.1 - 2.0 * top).max(0.0),
    }
}

/// How large the sheet is drawn.
#[derive(Clone, Copy)]
pub(super) struct Size {
    /// Against a desk at the middle text step.
    pub zoom: f32,
    /// In a low window, a phone's.
    pub low: bool,
}

impl Size {
    /// In a window seen this high, on a canvas laid out at `ui` of its size,
    /// at the player's text step.
    pub fn of(seen: Vec2, ui: f32, step: f32) -> Self {
        let low = seen.y < SHORT && ui > 0.0;
        let zoom = if low {
            // Its bars are one line, which larger writing would break.
            (READABLE * step.min(1.1) / ui).clamp(1.0, 2.2)
        } else {
            // Below this the small words are no longer read, whatever the
            // canvas is laid out at.
            step.max(0.9).max(READABLE / ui.max(0.5))
        };
        Self { zoom, low }
    }
}

/// The least any window draws the sheet at, against a desk.
const READABLE: f32 = 0.82;

/// A line of writing. It wraps where `wraps`.
fn say(
    commands: &mut Commands,
    pen: Pen<'_>,
    text: &str,
    (size, ink): (f32, Color),
    bold: bool,
    wraps: bool,
) -> Entity {
    let size = size * pen.zoom;
    let face = if bold {
        tf_bold(pen.fonts, size)
    } else {
        tf(pen.fonts, size)
    };
    let line = commands
        .spawn((
            Text::new(text.to_owned()),
            face,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    if !wraps {
        commands.entity(line).insert(TextLayout::no_wrap());
    }
    line
}

/// A mark out of the icon font.
fn mark(commands: &mut Commands, pen: Pen<'_>, glyph: char, size: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(pen.fonts, size * pen.zoom),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

/// What a button says of itself.
enum Tells {
    /// It can be pressed.
    Ready,
    /// It is on, and can be pressed.
    On,
    /// It cannot be pressed now.
    Dead,
}

/// A square button of one mark. Its tooltip names it, and its key.
fn key(
    commands: &mut Commands,
    pen: Pen<'_>,
    look: Look,
    glyph: char,
    control: TriggerPress,
    hint: String,
    tells: &Tells,
) -> Entity {
    let ink = match tells {
        Tells::Ready => palette::DOCK_INK,
        Tells::On => Color::WHITE,
        Tells::Dead => SOFT.with_alpha(0.38),
    };
    let glyph = mark(commands, pen, glyph, 13.0, ink);
    let side = look.key();
    let button = commands
        .spawn((
            Node {
                width: look.px(side),
                height: look.px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(look.px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(if matches!(tells, Tells::On) {
                KEY_LIT
            } else {
                Color::NONE
            }),
            BorderColor::all(Color::NONE),
            Hint(hint),
        ))
        .add_child(glyph)
        .id();
    match tells {
        Tells::Dead => {
            commands.entity(button).insert(Pickable::default());
        }
        Tells::On => {
            commands.entity(button).insert((
                control,
                UiButton,
                Feel::tinting_to(KEY_LIT, KEY_BRIGHT),
            ));
        }
        Tells::Ready => {
            commands.entity(button).insert((
                control,
                UiButton,
                Feel::tinting_to(Color::NONE, KEY_LIT),
            ));
        }
    }
    button
}

/// A name with its key behind it.
fn keyed(lang: Lang, name: &str, cap: &str) -> String {
    Phrase::ShelfTipKeyed.fill(lang, &[name, cap])
}

/// A row that only holds others.
fn line(commands: &mut Commands, look: Look, gap: f32, justify: JustifyContent) -> Entity {
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: justify,
                column_gap: look.px(gap),
                min_width: look.px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// What the whole sheet is drawn from.
#[derive(Clone, Copy)]
pub(super) struct Drawn<'a> {
    pub lang: Lang,
    pub sheet: &'a Sheet,
    pub arrangement: &'a Arrangement,
    pub rows: &'a [BrowseRow],
    pub grid: GridCtx<'a>,
    pub faces: &'a FaceCtx<'a>,
    pub decision: Option<baylee_client_core::interaction::DecisionId>,
}

/// Where it is drawn.
#[derive(Clone, Copy)]
pub(super) struct Stand {
    pub place: Placement,
    /// The window as it is seen, whatever canvas is laid out in it.
    pub seen: Vec2,
    pub zoom: f32,
    pub ui: f32,
    pub touch: bool,
    pub scroll_y: f32,
    /// The heights the list is held to, as they were measured last.
    pub held: Option<drag::Held>,
}

/// The sheet, or its bar, in a band of its own.
#[allow(clippy::too_many_lines)] // one surface, from its head to its foot
pub(super) fn spawn_sheet(
    commands: &mut Commands,
    drawn: Drawn<'_>,
    stand: Stand,
    textures: &mut CardTextures,
    assets: &AssetServer,
    cards: &mut Option<&mut UiCards<'_>>,
) -> Entity {
    let pile = drawn.arrangement.cards(Row::Pile(0));
    let runs = drawn.sheet.runs(pile, &drawn.grid.view.trigger_order);
    let mut look = Look::of(
        (stand.place.width, stand.place.height),
        stand.seen,
        (stand.zoom, stand.ui),
        stand.touch,
        runs.len(),
    );
    let folded = drawn.sheet.desk.folded;
    let (top, bottom) = if look.short {
        // The corner's own controls stay over everything.
        (crate::hud::TOP_CLEAR, 6.0)
    } else {
        (
            crate::hud::TOP_CLEAR + CLEAR,
            crate::hud::HAND_ZONE_H + CLEAR,
        )
    };
    let frame = commands
        .spawn((
            TrayBand,
            Node {
                position_type: PositionType::Absolute,
                left: look.px(0),
                right: look.px(0),
                top: px(top),
                bottom: px(bottom),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                justify_content: if folded {
                    JustifyContent::FlexStart
                } else if super::FINGER.get().phone {
                    // Over the whole of the bar, its answer where the bar's was.
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::Center
                },
                ..default()
            },
            // The whole of a low window is the sheet's, and what a finger has
            // raised over the shelf stands under it.
            ZIndex(if look.short && !folded {
                crate::hud::Z_PREVIEW - 1
            } else {
                crate::hud::Z_SHEET
            }),
            Pickable::IGNORE,
        ))
        .id();
    let whole = stand.place.width;
    let place = if folded {
        // In the middle, and as wide as what it says: wider than the sheet
        // where the clock has a word in it, and never out of the band.
        let band = whole + 2.0 * stand.place.left;
        Node {
            min_width: px((FOLDED * look.zoom).min(whole)),
            max_width: px(whole.max(band - 2.0 * CLEAR)),
            align_self: AlignSelf::Center,
            ..default()
        }
    } else {
        Node {
            width: px(whole),
            margin: UiRect::left(px(stand.place.left)),
            ..default()
        }
    };
    let panel = commands
        .spawn((
            TrayPanel,
            Node {
                max_height: percent(100),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(look.px(1)),
                border_radius: BorderRadius::all(look.px(RADIUS)),
                ..place
            },
            BackgroundColor(palette::DOCK_GROUND),
            crate::hud::ledge::log::log_glass_ground(),
            BorderColor::all(palette::DOCK_EDGE),
            palette::elevation_sheet(),
        ))
        .id();
    commands.entity(frame).add_child(panel);
    let outlook = outlook::Outlook::of(&drawn, &runs);
    look.outlook = outlook.width(&drawn, look);
    let waiting = &drawn.grid.view.trigger_order;
    look.twins = waiting
        .iter()
        .enumerate()
        .any(|(at, one)| waiting[..at].iter().any(|other| other.twin == one.twin));
    commands.insert_resource(ghosts::Telling::of(&drawn, &runs, &outlook, look));
    if folded {
        let bar = head::spawn_bar(commands, &drawn, look, pile, &outlook);
        commands.entity(panel).add_child(bar);
        return frame;
    }
    let head = head::spawn_head(commands, &drawn, look, pile, runs.len());
    let list = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: look.px(0),
                min_height: look.px(0),
                max_height: stand.held.map_or(Val::Auto, |held| px(held.list)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            // The scroll stop is the sum of the row heights. Snapping each
            // row separately can cut the last one on a scaled phone canvas.
            bevy::ui::LayoutConfig {
                use_rounding: false,
            },
            crate::hud::Scrolls,
            // Another page stands in the rows' place, and takes their room.
            if drawn.sheet.desk.page == Page::Rows {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            TrayScroll(0),
            ScrollPosition(Vec2::new(0.0, stand.scroll_y)),
        ))
        .id();
    row::spawn_rows(
        commands, list, &drawn, &runs, &outlook, look, textures, assets, cards,
    );
    drag::spawn_gap(commands, list, look);
    let body = commands
        .spawn((
            TriggerBody,
            Node {
                min_height: look.px(0),
                height: stand.held.map_or(Val::Auto, |held| px(held.room)),
                flex_shrink: 1.0,
                // Air between the last row and the foot, which the list's own
                // height does not count.
                margin: UiRect::bottom(look.px(if look.short { 2.0 } else { 5.0 })),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(list)
        .id();
    let bar = crate::hud::ledge::log::scrollbar(
        commands,
        list,
        (palette::DOCK_EDGE.with_alpha(0.35), SOFT.with_alpha(0.4)),
        crate::hud::ledge::log::at_rest,
    );
    // Over the list's edge and not beside it, so the rows stand as wide with
    // it as without it.
    commands
        .entity(bar)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.position_type = PositionType::Absolute;
            node.right = look.px(3);
            node.top = look.px(4);
            node.bottom = look.px(4);
        });
    commands.entity(bar).insert((
        crate::hud::ledge::log::OnDemandScrollbar(list),
        Visibility::Hidden,
    ));
    commands.entity(body).add_child(bar);
    lines::spawn_fades(commands, body, look);
    commands.entity(panel).add_child(head);
    let first = lines::spawn_edge(commands, &drawn, look);
    commands.entity(panel).add_child(first);
    let foot = foot::spawn_foot(commands, &drawn, look, pile, &outlook);
    commands.entity(panel).add_children(&[body, foot]);
    let page = match drawn.sheet.desk.page {
        Page::Rows => None,
        Page::Counts => Some(pages::spawn_counts(commands, &drawn, look)),
        Page::Keys => Some(pages::spawn_keys(commands, &drawn, look)),
    };
    if let Some(page) = page {
        commands.entity(body).add_child(page);
    }
    let veil = lines::spawn_veil(commands);
    commands.entity(body).add_child(veil);
    frame
}

/// The corners of a row's card.
const PLATE_RADIUS: f32 = 6.0;
/// The panel's corners.
const RADIUS: f32 = 8.0;

/// Writes the time left into the sheet's head, in place: a head drawn anew
/// every second would take each button's warmth with it.
pub fn tell_the_time(
    duel: Res<crate::Duel>,
    mut cells: Query<(&mut Text, &mut TextColor), With<TriggerClock>>,
    mut thens: Query<(&mut Text, &mut TextColor, &mut Node, &TriggerAtZero), Without<TriggerClock>>,
    mut lines: Query<(&mut Node, &TriggerClockLine), Without<TriggerAtZero>>,
) {
    use crate::triggersheet::{AtZero, at_zero};
    use baylee_client_core::decisionclock::{ClockText, Urgency};
    let calm = duel
        .clock
        .urgency()
        .is_none_or(|urgency| urgency == Urgency::Calm);
    let zero = (!calm && !thens.is_empty())
        .then(|| at_zero(&duel))
        .flatten();
    let phrase = zero.map(|zero| match zero {
        AtZero::Shown => Phrase::TriggerZeroShown,
        AtZero::Offered => Phrase::TriggerZeroOffered,
        AtZero::Loses => Phrase::TriggerZeroLoses,
        AtZero::MayLose => Phrase::TriggerZeroMayLose,
    });
    let loses = matches!(zero, Some(AtZero::Loses | AtZero::MayLose));
    for (mut text, mut ink, mut node, TriggerAtZero(lang, line)) in &mut thens {
        let says = phrase.map_or("", |phrase| phrase.text(*lang));
        let says = says.lines().nth(*line).unwrap_or_default();
        if text.0 != says {
            says.clone_into(&mut text.0);
        }
        // An empty line would still be as high as one.
        let shown = if says.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != shown {
            node.display = shown;
        }
        // In the colour of the head, which warns of the order on show.
        let want = if loses { RED } else { SOFT };
        if ink.0 != want {
            ink.0 = want;
        }
    }
    for (mut node, line) in &mut lines {
        let (direction, align) = match (loses, line.under) {
            (true, _) => (FlexDirection::Row, AlignItems::Center),
            (false, true) => (FlexDirection::Column, AlignItems::FlexEnd),
            (false, false) => (FlexDirection::Row, AlignItems::Baseline),
        };
        if (node.flex_direction, node.align_items) != (direction, align) {
            node.flex_direction = direction;
            node.align_items = align;
        }
    }
    for (mut text, mut ink) in &mut cells {
        // Said once it matters: a calm clock is the shelf's.
        let left = duel
            .clock
            .urgency()
            .filter(|urgency| *urgency != Urgency::Calm)
            .zip(duel.clock.shown());
        let says = left.map(|(_, left)| ClockText::of(left));
        let says = says.as_ref().map_or("", ClockText::as_str);
        if text.0 != says {
            says.clone_into(&mut text.0);
        }
        let want = match left {
            Some((Urgency::Last, _)) => palette::DANGER,
            _ => palette::CANDLE,
        };
        if ink.0 != want {
            ink.0 = want;
        }
    }
}

/// Lights on the table what the row under the pointer comes from and is
/// about, or the row the keyboard is on.
pub fn light_the_table(
    mut duel: ResMut<crate::Duel>,
    rows: Query<(&TriggerRow, &bevy::picking::hover::PickingInteraction)>,
) {
    use bevy::picking::hover::PickingInteraction;
    if duel.trigger_sheet.is_none() {
        return;
    }
    let pointed = rows
        .iter()
        .find(|(_, hover)| **hover != PickingInteraction::None)
        .map(|(row, _)| row.object);
    let object = pointed.or_else(|| duel.interaction.as_ref()?.arrangement()?.focused());
    let lit = object
        .and_then(|object| {
            let view = duel.view.as_ref()?;
            let trigger = view.trigger_order.iter().find(|t| t.handle == object)?;
            Some(crate::triggersheet::lit_by(trigger))
        })
        .unwrap_or_default();
    if duel.triggers.lit != lit {
        duel.triggers.lit = lit;
    }
}

#[cfg(test)]
mod tests;
