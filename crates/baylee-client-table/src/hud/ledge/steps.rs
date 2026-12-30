//! The step of the turn on a phone: at the bar's left end the current one in
//! words, with whose turn it is, and on a tap every step of both turns with
//! the stops on them. The letters on the players' plates are too small there
//! to be read or hit, so the plates have none. On a larger glass the mats
//! have them, and a finger's tap on them opens the same sheet.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::hud::{SeatStep, StepPace};
use crate::shellkit::phone;
use crate::ui_button::{Clicks, TapReads, UiButton};
use baylee_client_core::automation::{PhaseOrders, RAIL_ROWS, RailRow, RailSide, RailStop};
use baylee_core::ids::PlayerId;

/// How large the step is written on the bar.
const CHIP_PT: f32 = 12.5;
const CHIP_PAD: f32 = 8.0;
const CHIP_AIR: f32 = 5.0;
/// The mark that says whose turn it is.
const MARK: f32 = 9.0;

/// How wide the step stands on the bar: as its longest name in this language
/// is, so the bar holds still while the turn goes on.
pub(super) fn chip_w(lang: Lang) -> f32 {
    let names = RAIL_ROWS.into_iter().map(|row| row.name().text(lang));
    let widest = names
        .map(|name| crate::hud::text_width(name, CHIP_PT * crate::hud::UI_SCALE, true))
        .fold(0.0, f32::max);
    (widest + MARK + CHIP_AIR + 2.0 * CHIP_PAD + 4.0).ceil()
}

/// The step on the bar. A press opens and shuts the sheet.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepChip;

/// The sheet of all steps.
#[derive(Component)]
pub struct StepSheet;

/// What the two were last drawn from.
#[derive(Resource, Default, Clone, PartialEq)]
pub struct StepRevision {
    specialized: bool,
    controls: Controls,
    /// Where a phone's bar ends, which the sheet stands on.
    floor: f32,
    lang: Option<Lang>,
    now: Option<(PlayerId, RailRow)>,
    mine: bool,
    open: bool,
    /// The stops, drawn only while the sheet is open.
    stops: Vec<RailStop>,
}

/// Spawns the two, empty, with the shelf's other retained nodes.
pub(in crate::hud) fn spawn(commands: &mut Commands) -> [Entity; 2] {
    let hidden = || Node {
        display: Display::None,
        ..default()
    };
    [
        commands
            .spawn((StepChip, hidden(), ZIndex(Z_LEDGE + 1), UiButton))
            .id(),
        commands
            .spawn((
                StepSheet,
                hidden(),
                BackgroundColor(palette::DIALOG),
                BorderColor::all(palette::DIALOG_LINE),
                palette::elevation_upward(),
                ZIndex(Z_MENU),
                crate::hud::Scrolls,
                ScrollPosition::default(),
                Pickable::default(),
            ))
            .id(),
    ]
}

fn chip_node(lang: Lang, controls: Controls) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(phone::EDGE),
        bottom: px(hand::HAND_ZONE_H - hand::LEDGE_H + (phone::BAR - controls.hit) * 0.5),
        width: px(chip_w(lang)),
        height: px(controls.hit),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(CHIP_PAD)),
        column_gap: px(CHIP_AIR),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(7)),
        overflow: Overflow::clip(),
        ..default()
    }
}

fn sheet_node(controls: Controls, floor: f32) -> Node {
    let sheet = Node {
        position_type: PositionType::Absolute,
        left: px(EDGE),
        right: px(EDGE),
        bottom: px(hand::HAND_ZONE_H + controls.hit),
        max_width: px(SHEET_W),
        margin: UiRect::horizontal(Val::Auto),
        flex_direction: FlexDirection::Column,
        row_gap: px(2.0 * CELL_AIR),
        padding: UiRect::all(px(PAD)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(STRIP_R)),
        ..default()
    };
    if !controls.phone {
        return sheet;
    }
    Node {
        left: px(phone::EDGE),
        right: px(super::PHONE_DOORS),
        // From the glass's top down, as the game menu: as high as its rows
        // are, and no higher than the room over the hand.
        top: px(phone::TOP),
        bottom: Val::Auto,
        max_height: px(phone::HEIGHT - phone::TOP - floor - phone::GAP),
        max_width: Val::Auto,
        margin: UiRect::ZERO,
        padding: UiRect::all(px(phone::PAD)),
        justify_content: JustifyContent::SpaceBetween,
        overflow: Overflow::scroll_y(),
        ..sheet
    }
}

/// As wide as five steps beside the name of their half ever need to be.
const SHEET_W: f32 = 900.0;
/// The room for whose turns a half is about.
const HEAD_W: f32 = 108.0;
/// How many steps stand side by side.
const IN_A_ROW: u16 = 5;
const CELL_AIR: f32 = 8.0;
/// A legend's sample of a step's ground.
const SWATCH: Vec2 = Vec2::new(18.0, 11.0);
const PAD: f32 = 10.0;

/// Draws the step and, while it is open, the sheet; a press on the step
/// opens and shuts it. The step stands on a phone's bar alone, the sheet
/// wherever a finger asks for it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system
pub fn sync_steps(
    mut commands: Commands,
    mut presses: Clicks<StepChip>,
    mut duel: ResMut<Duel>,
    fonts: Option<Res<UiFonts>>,
    settings: Res<crate::settings::ClientSettings>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    pace: Option<Res<StepPace>>,
    (input, ui): (
        Option<Res<crate::shellkit::InputClass>>,
        Option<Res<UiScale>>,
    ),
    mut revision: ResMut<StepRevision>,
    chip: Query<(Entity, Option<&Children>), With<StepChip>>,
    sheet: Query<(Entity, Option<&Children>), With<StepSheet>>,
) {
    let pressed = !presses.read().is_empty();
    let (Ok((chip, inside)), Ok((sheet, cells)), Some(fonts)) =
        (chip.single(), sheet.single(), fonts)
    else {
        return;
    };
    let controls = Controls::of(&duel, input.as_deref(), ui.as_deref());
    let stands = controls.gestures && duel.ending().is_none();
    if pressed && stands && controls.phone {
        duel.steps_open = !duel.steps_open;
        if duel.steps_open {
            duel.game_menu = false;
            duel.hand_drawer.swipe(false);
        }
    } else if duel.steps_open && (duel.game_menu || !stands) {
        duel.steps_open = false;
    }
    let lang = Lang::of(&settings.lang);
    let shown = pace.as_ref().and_then(|pace| pace.0.shown());
    let now = duel.view.as_ref().filter(|_| stands).map(|view| {
        shown.map_or_else(
            || (view.active, RailRow::current(view.phase, view.step)),
            |shown| (shown.active, shown.row()),
        )
    });
    let orders = prefs.as_ref().map(|prefs| &prefs.all().orders);
    let next = StepRevision {
        specialized: duel.view.as_ref().is_some_and(|view| view.table.is_some()),
        controls,
        lang: Some(lang),
        now,
        mine: duel
            .view
            .as_ref()
            .zip(now)
            .is_some_and(|(view, (active, _))| {
                baylee_client_core::decision::shares_turn(view, active, view.seat)
            }),
        floor: crate::hud::hand_drawer::floor(&duel),
        open: duel.steps_open,
        stops: orders.filter(|_| duel.steps_open).map_or_default(stops_of),
    };
    let drawn = !controls.phone || inside.is_some_and(|kids| !kids.is_empty());
    if *revision == next && (drawn || now.is_none()) {
        return;
    }
    for child in inside.into_iter().chain(cells).flatten() {
        commands.entity(*child).try_despawn();
    }
    *revision = next.clone();
    let hidden = Node {
        display: Display::None,
        ..default()
    };
    let Some((_, row)) = now else {
        commands.entity(chip).insert(hidden.clone());
        commands.entity(sheet).insert(hidden);
        return;
    };
    if controls.phone {
        draw_step(&mut commands, &fonts, lang, chip, &next, row);
    } else {
        commands.entity(chip).insert(hidden.clone());
    }
    if !next.open {
        commands.entity(sheet).insert(hidden);
        return;
    }
    commands
        .entity(sheet)
        .insert(sheet_node(controls, next.floor));
    if let Some(orders) = orders {
        fill(
            &mut commands,
            &fonts,
            (lang, controls),
            sheet,
            orders,
            &next,
        );
    }
}

/// The step on the bar: whose turn it is, and the step in words.
fn draw_step(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    chip: Entity,
    next: &StepRevision,
    row: RailRow,
) {
    let controls = next.controls;
    let ground = if next.open {
        palette::DIALOG_LIT
    } else {
        palette::DOCK_GROUND
    };
    commands.entity(chip).insert((
        chip_node(lang, controls),
        BackgroundColor(ground),
        BorderColor::all(if next.mine {
            palette::CANDLE.with_alpha(0.7)
        } else {
            palette::DOCK_EDGE
        }),
        Feel::new(ground),
        icons::tip(
            lang,
            row.name().text(lang),
            None,
            Phrase::RailExplain.text(lang),
        ),
    ));
    let ink = if next.mine {
        palette::CANDLE
    } else {
        palette::DOCK_INK
    };
    let mark = turn_mark(commands, next.mine, ink);
    let name = commands
        .spawn((
            Text::new(row.name().text(lang)),
            crate::hud::tf_bold(fonts, controls.size(CHIP_PT)),
            TextLayout::no_wrap(),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(chip).add_children(&[mark, name]);
}

/// Whose turn it is: a full disc for mine, a ring for theirs.
fn turn_mark(commands: &mut Commands, mine: bool, ink: Color) -> Entity {
    commands
        .spawn((
            Node {
                width: px(MARK),
                height: px(MARK),
                flex_shrink: 0.0,
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(ink),
            BackgroundColor(if mine { ink } else { Color::NONE }),
            Pickable::IGNORE,
        ))
        .id()
}

/// Puts the sheet away with a press outside it, as the game menu goes; the
/// step on the bar opened it and shuts it itself.
#[allow(clippy::type_complexity)] // a Bevy query
pub fn close_the_steps_on_a_press_outside(
    presses: crate::input::Pressing,
    sheet: Query<(), Or<(With<StepSheet>, With<StepChip>)>>,
    mut duel: ResMut<Duel>,
) {
    if duel.steps_open && presses.outside(|entity| sheet.contains(entity)) {
        duel.steps_open = false;
    }
}

/// Every stop of both sides, in the order they are drawn.
fn stops_of(orders: &PhaseOrders) -> Vec<RailStop> {
    RailSide::BOTH
        .into_iter()
        .flat_map(|side| RAIL_ROWS.into_iter().map(move |row| orders.stop(side, row)))
        .collect()
}

/// The sheet's two halves: my turns and the opponents', a control a step.
/// The steps nobody gets priority in are left out: there is no stop to set.
/// Whose turns they are stands beside them and not above, so that all four
/// rows fit between a phone's upper edge and its bar.
fn fill(
    commands: &mut Commands,
    fonts: &UiFonts,
    (lang, controls): (Lang, Controls),
    sheet: Entity,
    orders: &PhaseOrders,
    at: &StepRevision,
) {
    for side in RailSide::BOTH {
        let (words, here) = match side {
            RailSide::Mine => (Phrase::YourTurns, at.mine),
            RailSide::Theirs if at.specialized => (Phrase::OtherTurns, !at.mine),
            RailSide::Theirs => (Phrase::TheirTurns, !at.mine),
        };
        let head = commands
            .spawn((
                Text::new(words.text(lang)),
                crate::hud::tf(fonts, controls.size(12.0)),
                TextColor(palette::DIALOG_SOFT),
                crate::hud::Hint(Phrase::RailExplain.text(lang).to_owned()),
                TapReads,
                Pickable::default(),
                Node {
                    width: px(HEAD_W),
                    flex_shrink: 0.0,
                    ..default()
                },
            ))
            .id();
        let grid = commands
            .spawn((
                Node {
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(IN_A_ROW, 1.0),
                    flex_grow: 1.0,
                    column_gap: px(CELL_AIR),
                    row_gap: px(CELL_AIR),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let half = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(CELL_AIR),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(half).add_children(&[head, grid]);
        commands.entity(sheet).add_child(half);
        for row in RAIL_ROWS.into_iter().filter(|row| row.grants_priority()) {
            let now = here && at.now.is_some_and(|(_, current)| current == row);
            let cell = cell(
                commands,
                fonts,
                (row.name().text(lang), controls),
                orders.stop(side, row),
                now.then_some(at.mine),
            );
            commands.entity(cell).insert(SeatStep { side, row });
            commands.entity(grid).add_child(cell);
        }
    }
    let legend = legend(commands, fonts, lang, controls);
    commands.entity(sheet).add_child(legend);
}

/// What the three grounds of a step mean, in one line under them.
fn legend(commands: &mut Commands, fonts: &UiFonts, lang: Lang, controls: Controls) -> Entity {
    let line = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: px(2.0 * CELL_AIR),
                margin: UiRect::left(px(HEAD_W + CELL_AIR)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (stop, words) in [
        (RailStop::Skip, Phrase::StopLegendSkip),
        (RailStop::Stop, Phrase::StopLegendStop),
        (RailStop::Hard, Phrase::StopLegendHard),
    ] {
        let part = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(CHIP_AIR),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|part| {
                part.spawn((
                    Node {
                        width: px(SWATCH.x),
                        height: px(SWATCH.y),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(grounds(stop).0),
                    BorderColor::all(palette::DIALOG_LINE),
                    Pickable::IGNORE,
                ));
                part.spawn((
                    Text::new(words.text(lang)),
                    crate::hud::tf(fonts, controls.size(11.0)),
                    TextColor(palette::DIALOG_SOFT),
                    Pickable::IGNORE,
                ));
            })
            .id();
        commands.entity(line).add_child(part);
    }
    line
}

/// The ground and the ink of a step with this stop.
fn grounds(stop: RailStop) -> (Color, Color) {
    match stop {
        RailStop::Skip => (palette::DOCK_GROUND, palette::DIALOG_SOFT),
        RailStop::Stop => (palette::CANDLE.with_alpha(0.26), palette::DIALOG_INK),
        RailStop::Hard => (palette::DANGER.with_alpha(0.42), palette::DIALOG_INK),
    }
}

/// One step: dark where it is passed, lit where the table stops, red where it
/// stops even while skipping ahead. The current one (`now`, with whether the
/// turn is mine) wears the candle's rim and the mark the bar shows it with.
fn cell(
    commands: &mut Commands,
    fonts: &UiFonts,
    (words, controls): (&str, Controls),
    stop: RailStop,
    now: Option<bool>,
) -> Entity {
    let (ground, ink) = grounds(stop);
    let rim = if now.is_some() {
        palette::CANDLE
    } else {
        palette::DIALOG_LINE
    };
    let cell = commands
        .spawn((
            Node {
                min_width: px(0),
                height: px(controls.hit),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(px(4)),
                column_gap: px(CHIP_AIR),
                border: UiRect::all(px(if now.is_some() { 2 } else { 1 })),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
            UiButton,
            Feel::new(ground),
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(words),
            crate::hud::tf_bold(fonts, controls.size(12.5)),
            // A long name takes two lines rather than its neighbour's room.
            TextLayout::justify(Justify::Center),
            TextColor(ink),
            Node {
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(mine) = now {
        let mark = turn_mark(commands, mine, palette::CANDLE);
        commands.entity(cell).add_child(mark);
    }
    commands.entity(cell).add_child(label);
    cell
}
