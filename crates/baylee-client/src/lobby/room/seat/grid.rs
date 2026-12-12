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
    let mut walked = 0;
    for (row, players) in rows.iter().enumerate() {
        let count = players.len();
        let grid = commands
            .spawn((
                Node {
                    display: Display::Grid,
                    width: percent(100),
                    align_self: AlignSelf::Center,
                    max_width: kit.m.px(318. * count as f32),
                    min_width: px(0),
                    flex_shrink: 0.,
                    grid_template_columns: vec![RepeatedGridTrack::flex(
                        u16::try_from(count).unwrap_or(1),
                        1.,
                    )],
                    column_gap: kit.m.px(10.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(grid);
        for (col, &i) in players.iter().enumerate() {
            let outside = col == 0 || col + 1 == count;
            let rise = if count > 2 && outside {
                kit.m.px(14.)
            } else {
                px(0)
            };
            let cell = commands
                .spawn((
                    Node {
                        min_width: px(0),
                        flex_direction: FlexDirection::Column,
                        margin: if row == 0 {
                            UiRect::top(rise)
                        } else {
                            UiRect::bottom(rise)
                        },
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
        if row == 0 {
            teams::drag::bar(commands, parent, state, kit, game);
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
                let mut all = rows.concat();
                all.sort_unstable();
                assert_eq!(all, (0..n).collect::<Vec<_>>());
            }
        }
    }
}
