//! Clockwise seating. Team edits never reorder seats or their hit regions.
#[allow(clippy::wildcard_imports)]
use super::*;

fn arcs(n: usize, limit: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return Vec::new();
    }
    let width = if n <= limit {
        n
    } else if n <= 2 * limit {
        n.div_ceil(2)
    } else {
        limit
    };
    let order = (0..n).collect::<Vec<_>>();
    order
        .chunks(width)
        .enumerate()
        .map(|(i, chunk)| {
            let mut row = chunk.to_vec();
            if i % 2 == 1 {
                row.reverse();
            }
            row
        })
        .collect()
}

// Two tracks per seat let an odd last row sit half a seat in from either
// edge. A single grid gives *all* players the same width and row height.
fn start(width: usize, count: usize, col: usize) -> i16 {
    i16::try_from(1 + width - count + 2 * col).unwrap_or(1)
}

pub(in crate::lobby::room) fn draw(
    commands: &mut Commands,
    parent: Entity,
    details: Entity,
    state: &LobbyState,
    kit: Kit,
    m: Metrics,
    index: usize,
) -> Vec<(u8, Entity, bool)> {
    let game = &state.lobby.games()[index];
    let limit = match kit.m.frame {
        ShellFrame::Wide | ShellFrame::Vast => 4,
        _ => 2,
    };
    let rows = arcs(game.seats.len(), limit);
    let mut anchors = Vec::new();
    let Some(width) = rows.first().map(Vec::len) else {
        return anchors;
    };
    let middle = rows.len().div_ceil(2);
    let mut tracks = vec![GridTrack::fr(1.); rows.len()];
    if game.yours {
        tracks.insert(middle, GridTrack::auto());
    }
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                align_self: AlignSelf::Center,
                max_width: kit.m.px(318. * width as f32),
                min_width: px_fixed(0.),
                flex_shrink: 0.,
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    u16::try_from(2 * width).unwrap_or(2),
                    1.,
                )],
                grid_template_rows: tracks,
                column_gap: kit.m.px(10.),
                row_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(grid);
    let mut walked = 0;
    for (row, players) in rows.iter().enumerate() {
        for (col, &i) in players.iter().enumerate() {
            let cell = commands
                .spawn((
                    Node {
                        min_width: px_fixed(0.),
                        flex_direction: FlexDirection::Column,
                        grid_column: GridPlacement::start_span(start(width, players.len(), col), 2),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(grid).add_child(cell);
            if let Some(anchor) = seat_card(
                commands,
                cell,
                details,
                state,
                m,
                kit,
                index,
                &game.seats[i],
                &mut walked,
            ) {
                anchors.push(anchor);
            }
        }
        if row + 1 == middle {
            teams::drag::bar(commands, grid, state, kit, game);
        }
    }
    anchors
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clockwise_seats_wrap_without_losing_a_chair() {
        assert_eq!(arcs(8, 4), [vec![0, 1, 2, 3], vec![7, 6, 5, 4]]);
        for n in 2..=8 {
            for width in [2, 4] {
                let rows = arcs(n, width);
                assert!(rows.iter().all(|row| row.len() <= width));
                for row in &rows {
                    let width = rows[0].len();
                    let left = start(width, row.len(), 0) - 1;
                    let right = i16::try_from(2 * width).unwrap()
                        - start(width, row.len(), row.len() - 1)
                        - 1;
                    assert_eq!(left, right);
                }
                let mut all = rows.concat();
                all.sort_unstable();
                assert_eq!(all, (0..n).collect::<Vec<_>>());
            }
        }
    }
}
