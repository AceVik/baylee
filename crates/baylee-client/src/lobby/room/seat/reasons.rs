//! The warning at a chair's deck: a gold tab on the leading edge of the deck
//! field, seen at a glance, whose tooltip says all the table has against it.
//!
//! The tab is a control of its own over the field, which opens the picker.
//! Pointer, focus and a held finger open the tooltip as they do every other;
//! a press keeps it, `Esc` or another press puts it away.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::controls::{FocusTooltip, Tooltip, TooltipHold};
use baylee_cardtext::HiddenViolation;
use baylee_client_core::deckcheck::format_name;
use baylee_client_core::lobby::tablerules;
use bevy::input::keyboard::Key;
use bevy::picking::events::PointerPress;
use bevy::picking::hover::PickingInteraction;

/// The most reasons under each other before a second column stands beside
/// them, and the most columns.
const ROWS: usize = 14;
const COLUMNS: usize = 3;

/// How long the triangle takes to fade and come back, in seconds, and the least
/// that is seen of it.
const BREATH: f32 = 2.4;
const LEAST: f32 = 0.42;

/// A plate whose triangle breathes.
#[derive(Component)]
struct Breathes;

/// How much of the triangle is seen at `at` seconds.
fn breath(at: f32, still: bool) -> f32 {
    if still {
        return 1.0;
    }
    let swing = (at / BREATH * std::f32::consts::TAU).cos();
    LEAST + (1.0 - LEAST) * (0.5 + 0.5 * swing)
}

/// All of them together, by the client's own clock: a page drawn again does
/// not start one over.
fn breathe(
    time: Res<Time<Real>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    plates: Query<&Children, With<Breathes>>,
    mut inks: Query<&mut TextColor>,
) {
    let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
    let seen = breath(time.elapsed_secs_wrapped() % BREATH, still);
    for glyph in plates.iter().flatten() {
        if let Ok(mut ink) = inks.get_mut(*glyph) {
            let color = ink.0.with_alpha(seen);
            ink.set_if_neq(TextColor(color));
        }
    }
}

pub(in crate::lobby) fn install(app: &mut App) {
    app.add_systems(Update, breathe);
}

/// The tab at this chair's deck.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::lobby) struct WarningTab(pub(in crate::lobby) u32);

/// What the player ordered for one chair's reasons.
pub(in crate::lobby) type Held = Option<(u32, TooltipHold)>;

/// The tab is pressed: its reasons stay, or go where they already stayed.
pub(in crate::lobby) fn press(held: &mut Held, seat: u32) {
    let hold = if *held == Some((seat, TooltipHold::Open)) {
        TooltipHold::Shut
    } else {
        TooltipHold::Open
    };
    *held = Some((seat, hold));
}

/// How much of the deck field the tab takes.
fn width(kit: Kit) -> f32 {
    if kit.m.touch() {
        kit.m.hit
    } else {
        kit.m.scaled(30.)
    }
}

/// Moves what the field says beside the tab.
pub(super) fn make_room(commands: &mut Commands, face: Entity, kit: Kit) {
    let left = px_fixed(width(kit) + kit.m.scaled(6.));
    commands
        .entity(face)
        .entry::<Node>()
        .and_modify(move |mut node| node.padding.left = left);
}

/// The tab, over the leading edge of the deck field `height` tall at the foot
/// of `line`.
pub(super) fn tab(
    commands: &mut Commands,
    line: Entity,
    chair: Chair,
    label: &str,
    height: f32,
) -> Entity {
    let Chair {
        state, kit, seat, ..
    } = chair;
    let plate = parts::warning_plate(commands, kit);
    commands
        .entity(plate)
        .insert(Breathes)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = percent(100);
            node.height = percent(100);
        });
    let tab = controls::hit(
        commands,
        kit,
        plate,
        Press::Room(RoomPress::DeckReasons(seat.seat)),
    );
    let wide = width(kit);
    commands
        .entity(tab)
        .insert((WarningTab(seat.seat), FocusTooltip))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.position_type = PositionType::Absolute;
            node.left = px_fixed(0.);
            node.bottom = px_fixed(0.);
            node.width = px_fixed(wide);
            node.min_width = px_fixed(0.);
            node.height = px_fixed(height);
        });
    if let Some((_, hold)) = state.room_reasons.filter(|(at, _)| *at == seat.seat) {
        commands.entity(tab).insert(hold);
    }
    let tip = sheet(commands, chair, label);
    commands.entity(tab).insert(Tooltip(tip));
    commands.entity(line).add_child(tab);
    tab
}

/// The tooltip: the deck and its format, every reason on a line of its own,
/// and whether it may be played all the same.
fn sheet(commands: &mut Commands, chair: Chair, label: &str) -> Entity {
    let Chair {
        state,
        kit,
        seat,
        index,
        ..
    } = chair;
    let lang = kit.lang();
    let game = &state.lobby.games()[index];
    // At a table that only warns a deck with something against it plays.
    let strict = game.rules.all().strict
        || seat.off_list
        || seat
            .deck_warning
            .as_ref()
            .is_some_and(|report| report.emperor);
    let format = seat
        .deck_warning
        .as_ref()
        .map_or(seat.format.as_str(), |report| report.format.as_str());
    let mut title = format_name(format, lang).to_owned();
    if !seat.deck.is_empty() {
        title = format!("{} · {title}", seat.deck);
    }
    if strict
        && seat.deck_warning.as_ref().is_some_and(|report| {
            report.emperor || !report.problems.is_empty() || !report.hidden.is_empty()
        })
    {
        title.push_str(" · ");
        title.push_str(Phrase::DeckTileIllegal.text(lang));
    }
    let mut said = reasons(state, game, seat);
    if said.is_empty() {
        said.push(label.to_owned());
    }
    let columns = if matches!(kit.m.frame, ShellFrame::Phone) {
        1
    } else {
        said.len().div_ceil(ROWS).clamp(1, COLUMNS)
    };
    let left_out = said.len().saturating_sub(columns * ROWS);
    said.truncate(columns * ROWS);
    if left_out > 0 {
        let more = Phrase::AndMore.fill(lang, &[&left_out.to_string()]);
        said.push(more.trim().to_owned());
    }
    let title = parts::line(commands, kit, &title, kit.m.text, tokens::GOLD);
    let size = if columns == 1 {
        kit.m.text
    } else {
        kit.m.small
    };
    let body = listing(commands, kit, &said, columns, size);
    let mut lines = vec![title, body];
    if !strict {
        let note = Phrase::RulesLenientHelp.text(lang);
        lines.push(parts::line(commands, kit, note, size, tokens::MUTED));
    }
    let wide = match columns {
        1 if matches!(kit.m.frame, ShellFrame::Phone) => 320.,
        1 => 420.,
        2 => 640.,
        _ => 900.,
    };
    let tip = controls::tooltip_sheet(commands, kit, wide, &lines);
    // A width of its own: in a box as wide as its words the lines that wrap
    // would be counted as one each, and run out of its foot.
    let wide = kit.m.px(wide);
    commands
        .entity(tip)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = wide;
            node.max_width = percent(96);
        });
    tip
}

/// The reasons under each other, in this many columns.
fn listing(
    commands: &mut Commands,
    kit: Kit,
    said: &[String],
    columns: usize,
    size: f32,
) -> Entity {
    let body = parts::row(commands, kit, false);
    commands
        .entity(body)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = percent(100);
            node.align_items = AlignItems::FlexStart;
        });
    for part in said.chunks(said.len().div_ceil(columns)) {
        let column = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(6.),
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px_fixed(0.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for reason in part {
            let line = parts::line(commands, kit, reason, size, tokens::INK);
            commands.entity(column).add_child(line);
        }
        commands.entity(body).add_child(column);
    }
    body
}

const fn hidden_reason(reason: HiddenViolation) -> Phrase {
    match reason {
        HiddenViolation::Banned => Phrase::BadgeBanned,
        HiddenViolation::Restricted => Phrase::BadgeRestricted,
        HiddenViolation::NotLegal => Phrase::BadgeNotLegal,
        HiddenViolation::TooManyCopies => Phrase::BadgeTooMany,
        HiddenViolation::OutsideIdentity => Phrase::BadgeOffColour,
        HiddenViolation::Leader => Phrase::BadgeNoLeader,
        HiddenViolation::RoomList => Phrase::RoomOffList,
    }
}

/// All the table has against a chair's deck, for those who sit at it. Never
/// infer card names from a local namesake: what is private stays a kind.
fn reasons(
    state: &LobbyState,
    game: &GameSummary,
    seat: &client_core::lobby::GameSeat,
) -> Vec<String> {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let Some(report) = &seat.deck_warning else {
        return Vec::new();
    };
    if !(game.yours || game.seated()) {
        return Vec::new();
    }
    let rules = game.rules.all();
    let (_, list) = rules.bans_of(&report.format);
    let list = list
        .map(|list| tablerules::list_words(lang, Some(list)))
        .or_else(|| lobby.table_list_name(game.rules.list.as_ref()?));
    let mut lines = lobby.problem_lines(
        &report.problems,
        &report.format,
        list.as_deref()
            .unwrap_or_else(|| Phrase::CheckList.text(lang)),
    );
    if report.emperor {
        lines.insert(0, Phrase::RoomDeckEmperor.text(lang).into());
    }
    if !report.hidden.is_empty() {
        let kinds = report
            .hidden
            .iter()
            .map(|&reason| hidden_reason(reason).text(lang))
            .collect::<Vec<_>>()
            .join(" · ");
        lines.push(Phrase::RoomDeckPrivate.fill(lang, &[&kinds]));
    }
    if report.catalog_missing {
        lines.push(Phrase::RoomDeckNoCatalog.text(lang).into());
    } else if report.unchecked {
        lines.push(Phrase::RoomDeckUnchecked.text(lang).into());
    }
    lines
}

/// `Esc` closes the reasons that stand open, before anything under them hears
/// it; a press elsewhere lets kept ones go; and what was put away may open
/// again once pointer and focus have left it.
pub(in crate::lobby) fn tend(
    mut commands: Commands,
    (mut codes, logical): (
        ResMut<ButtonInput<KeyCode>>,
        Option<ResMut<ButtonInput<Key>>>,
    ),
    mut state: ResMut<LobbyState>,
    mut presses: MessageReader<PointerPress>,
    focus: Res<bevy::input_focus::InputFocus>,
    tabs: Query<(Entity, &WarningTab, &Tooltip, &PickingInteraction)>,
    (tips, parents): (Query<&Visibility>, Query<&ChildOf>),
) {
    let pressed: Vec<Entity> = presses.read().map(|press| press.entity).collect();
    // Written past change detection: the hold is on the tab already, and the
    // page need not be drawn again for it.
    let state = state.bypass_change_detection();
    let stands = |tab: &WarningTab, tip: &Tooltip| {
        state.room_reasons == Some((tab.0, TooltipHold::Open))
            || tips.get(tip.0).is_ok_and(|v| *v == Visibility::Visible)
    };
    let open = tabs.iter().find(|(_, tab, tip, _)| stands(tab, tip));
    if codes.just_pressed(KeyCode::Escape)
        && let Some((entity, tab, ..)) = open
    {
        state.room_reasons = Some((tab.0, TooltipHold::Shut));
        commands.entity(entity).insert(TooltipHold::Shut);
        codes.clear_just_pressed(KeyCode::Escape);
        if let Some(mut logical) = logical {
            logical.clear_just_pressed(Key::Escape);
        }
        return;
    }
    let Some((seat, hold)) = state.room_reasons else {
        return;
    };
    let Some((entity, .., over)) = tabs.iter().find(|(_, tab, ..)| tab.0 == seat) else {
        state.room_reasons = None;
        return;
    };
    let mine = |at: Entity| at == entity || parents.iter_ancestors(at).any(|up| up == entity);
    let done = match hold {
        TooltipHold::Open => pressed.iter().any(|&at| !mine(at)),
        TooltipHold::Shut => *over == PickingInteraction::None && focus.get() != Some(entity),
    };
    if done {
        state.room_reasons = None;
        commands.entity(entity).try_remove::<TooltipHold>();
    }
}

#[cfg(test)]
mod tests;
