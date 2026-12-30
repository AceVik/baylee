//! Public room state only. The gateway's start decision remains separate
//! from individual seats' ready flags and the host's pending changes.
use super::{GameSummary, Kit, Phrase, controls, glyph, parts, px_fixed, tokens};
use crate::hud::{icon_tf, tf_bold};
use baylee_client_core::lobby::GameSeat;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;

/// Team identifiers need not be consecutive. Each unassigned chair is its
/// own opponent, even if several players are playing solo.
fn sides(seats: &[GameSeat]) -> String {
    let mut groups = std::collections::BTreeMap::<u8, usize>::new();
    let mut solo = 0;
    for seat in seats {
        if let Some(team) = seat.team.filter(|&t| t != 0) {
            *groups.entry(team).or_default() += 1;
        } else {
            solo += 1;
        }
    }
    if groups.is_empty() {
        return String::new();
    }
    groups
        .into_values()
        .chain(std::iter::repeat_n(1, solo))
        .map(|size| size.to_string())
        .collect::<Vec<_>>()
        .join(" vs ")
}

/// The middle of the desktop bar gives up its entire width before a
/// control needs to move. The rail and the Start hint retain the full reason.
pub(super) fn status(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    game: &GameSummary,
    reason: Option<&str>,
) {
    use baylee_client_core::lobby::play::Kind;
    let ready = game.startable && reason.is_none();
    let (icon, tint, label) = if ready {
        (
            glyph::CHECK,
            tokens::READY,
            Phrase::AllReady.text(kit.lang()),
        )
    } else {
        (
            glyph::HOURGLASS,
            tokens::GOLD,
            reason.unwrap_or_else(|| Phrase::RoomWaiting.text(kit.lang())),
        )
    };
    commands.entity(parent).entry::<Node>().and_modify(|mut n| {
        n.flex_basis = px(0);
        n.min_width = px(0);
        n.align_items = AlignItems::Center;
        n.justify_content = JustifyContent::Center;
        n.column_gap = px(8);
        n.overflow = Overflow::clip();
    });
    let distribution = sides(&game.seats);
    // The table's sentence beside it says who plays against whom.
    let said = Kind::of_game(game) != Kind::FreeForAll;
    if !said && !distribution.is_empty() && !super::teams::same_side(game) {
        let badge = parts::badge_with(commands, kit, '\u{f0c0}', &distribution, tokens::GOLD);
        commands.entity(parent).add_child(badge);
    }
    // Why it cannot start is read whole: a long reason takes a second line.
    let text = commands
        .spawn((
            Text::new(format!("{icon} ")),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(tint),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordBoundary),
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            TextSpan::new(format!(" {label}")),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tint),
        ))
        .id();
    commands.entity(parent).add_child(text);
}

/// A separate segment for each chair makes holes in the line-up visible.
/// The tooltip lists the corresponding seat numbers without colour coding.
pub(super) fn counters(commands: &mut Commands, parent: Entity, kit: Kit, game: &GameSummary) {
    let band = commands
        .spawn((
            Node {
                width: percent(100),
                flex_shrink: 0.,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                padding: UiRect::vertical(kit.m.px(7.)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.52)),
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::new(tokens::GOLD.with_alpha(0.055), percent(0)),
                ColorStop::new(Color::NONE, percent(50)),
                ColorStop::new(tokens::READY.with_alpha(0.09), percent(100)),
            ])),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(band);
    let lang = kit.lang();
    for (index, (icon, label, missing)) in [
        ('\u{f0c0}', Phrase::RoomOccupied, Phrase::RoomEmptySeat),
        (glyph::LIBRARY, Phrase::RoomDecks, Phrase::RoomNoDeck),
        (glyph::CHECK, Phrase::Ready, Phrase::NotReady),
    ]
    .into_iter()
    .enumerate()
    {
        let present = |s: &GameSeat| match index {
            0 => !s.open(),
            1 => !s.deck.is_empty(),
            _ => s.ready,
        };
        let seats = &game.seats;
        let count = seats.iter().filter(|s| present(s)).count();
        let total = seats.len();
        let tint = if count == total && total > 0 {
            tokens::READY
        } else {
            tokens::GOLD
        };
        let cell = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    align_items: AlignItems::Center,
                    row_gap: kit.m.px(2.),
                    border: UiRect::left(px(i32::from(index != 0))),
                    ..default()
                },
                BorderColor::all(tokens::BORDER),
                PickingInteraction::default(),
                Pickable::default(),
            ))
            .id();
        commands.entity(band).add_child(cell);
        let scale = if kit.m.frame == super::ShellFrame::Narrow {
            kit.m.text
        } else {
            kit.m.head
        };
        let number = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(5.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    Text::new(icon.to_string()),
                    icon_tf(kit.fonts, kit.m.small * 0.9),
                    TextColor(tint),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    Text::new(format!("{count}/{total}")),
                    tf_bold(kit.fonts, scale),
                    TextColor(tokens::INK),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            })
            .id();
        let name = parts::line(commands, kit, label.text(lang), kit.m.small, tokens::INK);
        let bar = segments(commands, kit, seats, present, tint, cell, missing);
        commands.entity(cell).add_children(&[number, name, bar]);
    }
}

fn segments(
    commands: &mut Commands,
    kit: Kit,
    seats: &[GameSeat],
    present: impl Fn(&GameSeat) -> bool,
    tint: Color,
    cell: Entity,
    missing: Phrase,
) -> Entity {
    let lang = kit.lang();
    let bar = commands
        .spawn((
            Node {
                width: percent(78),
                height: kit.m.px(3.),
                column_gap: px(2),
                margin: UiRect::top(kit.m.px(3.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut lines = Vec::new();
    for seat in seats {
        let active = present(seat);
        let color = if active {
            tint
        } else {
            tokens::MUTED.with_alpha(0.28)
        };
        let segment = commands
            .spawn((
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bar).add_child(segment);
        if !active {
            lines
                .push(Phrase::SeatNumbered.fill(lang, &[&seat.seat.saturating_add(1).to_string()]));
        }
    }
    if !lines.is_empty() {
        let hint = format!("{}\n{}", missing.text(lang), lines.join(" · "));
        controls::attach_tooltip(commands, cell, kit, &hint);
    }
    bar
}

/// Give the glyphs a common column so all rule text has one left edge.
pub(super) fn rule(commands: &mut Commands, parent: Entity, kit: Kit, icon: char, line: &str) {
    let row = parts::row(commands, kit, false);
    let mark = commands
        .spawn((
            Text::new(icon.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.9),
            Node {
                width: px_fixed(kit.m.text),
                flex_shrink: 0.,
                ..default()
            },
            TextLayout::default().with_justify(Justify::Center),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let words = parts::line(commands, kit, line, kit.m.small, tokens::INK);
    commands.entity(row).add_children(&[mark, words]);
    commands.entity(parent).add_child(row);
}

#[cfg(test)]
mod tests {
    use super::{GameSeat, sides};

    #[test]
    fn team_sizes_count_each_unassigned_seat_as_an_opponent() {
        let seats =
            [None, Some(4), Some(0), Some(2), Some(2), Some(4), Some(2)].map(|team| GameSeat {
                team,
                ..Default::default()
            });
        assert_eq!(sides(&seats), "3 vs 2 vs 1 vs 1");
        assert_eq!(sides(&seats[..1]), "");
    }
}
