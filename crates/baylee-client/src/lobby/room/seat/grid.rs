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
    // Let a duel breathe in the centre of a wide table. Four columns leave
    // the same room for the portrait controls on an eight-player table.
    let pitch = match width {
        1 | 2 => 356.,
        3 => 336.,
        _ => 318.,
    };
    let mut tracks = vec![GridTrack::fr(1.); rows.len()];
    if teams::drag::shown(game) {
        tracks.insert(middle, GridTrack::auto());
    }
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                width: percent(100),
                align_self: AlignSelf::Center,
                max_width: kit.m.px(pitch * width as f32),
                min_width: px_fixed(0.),
                flex_shrink: 0.,
                grid_template_columns: vec![RepeatedGridTrack::flex(
                    u16::try_from(2 * width).unwrap_or(2),
                    1.,
                )],
                grid_template_rows: tracks,
                column_gap: kit.m.px(if width >= 4 { 10. } else { 14. }),
                row_gap: kit.m.px(if two_touch_rows(kit, game) {
                    4.
                } else if low_cards(kit, game) {
                    6.
                } else {
                    10.
                }),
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
    use crate::shellkit::{ShellMetrics, TextSize, Viewport};
    use client_core::lobby::{GameListing, GameSeat};

    fn full_room(host: bool) -> (App, f32) {
        full_room_at(
            host,
            ShellMetrics::of(Viewport::desktop(1280., 1080.), TextSize::M),
        )
    }

    fn full_room_at(host: bool, m: ShellMetrics) -> (App, f32) {
        room_at(host, m, 8)
    }

    fn room_at(host: bool, m: ShellMetrics, count: u8) -> (App, f32) {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(Lang::De);
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "local".into(),
            username: None,
        });
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "local-table".into(),
                state: "waiting".into(),
                yours: host,
                places: Some(default()),
                seats: (0..count)
                    .map(|i| GameSeat {
                        seat: u32::from(i),
                        taken: true,
                        player: Some(format!("Long player name number {i}")),
                        team: Some(i + 1),
                        host: i == u8::from(!host),
                        you: i == 0,
                        deck: if i == 0 && !host {
                            String::new()
                        } else {
                            format!("A long deck name for chair {i}")
                        },
                        ..default()
                    })
                    .collect(),
                ..default()
            }])));
        let kit = Kit {
            fonts: &fonts,
            m,
            language: Lang::De,
        };
        let (kit, fields) = crate::lobby::form::table_targets(kit, Metrics::of(1280.));
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(900.),
                height: px_fixed(580.),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let details = commands.spawn(Node::default()).id();
        draw(&mut commands, root, details, &state, kit, fields, 0);
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        (app, kit.m.hit)
    }

    #[test]
    fn touch_seats_keep_map_portrait_and_team_targets_separate() {
        let touch = |w: f32, h: f32| Viewport {
            platform: crate::shellkit::Platform::Mobile,
            input: crate::shellkit::InputClass::Touch,
            ..Viewport::desktop(w, h)
        };
        let tablet = ShellMetrics::of(touch(1280., 800.), TextSize::M);
        assert_eq!(tablet.frame, ShellFrame::Wide);
        let (mut app, hit) = full_room_at(true, tablet);
        let world = app.world_mut();
        let mut controls = world.query::<(&Press, &ComputedNode, &bevy::ui::UiGlobalTransform)>();
        let mut bounds = |action| {
            let (_, node, pose) = controls
                .iter(world)
                .find(|(p, ..)| **p == Press::Room(action))
                .expect("touch control");
            Rect::from_center_size(pose.translation, node.size())
        };
        let top = bounds(RoomPress::Inspect(0));
        let bottom = bounds(RoomPress::Inspect(7));
        for at in 0..8 {
            let map = bounds(RoomPress::Places(places::Action::Inspect(at)));
            let inspect = bounds(RoomPress::Inspect(at));
            let team = bounds(RoomPress::TeamTarget(at + 1));
            assert!(map.width().min(map.height()) >= hit, "{map:?}");
            assert!(map.max.x <= inspect.min.x, "{map:?} {inspect:?}");
            assert!(inspect.width() >= hit && inspect.height() >= hit);
            assert!(team.width() >= hit && team.height() >= hit);
            assert!(team.min.y >= top.max.y && team.max.y <= bottom.min.y);
        }
    }

    /// A phone's seats stand two across as low cards: everything on them is
    /// as large as a finger needs and nothing covers anything, and four of
    /// them stand in sight with the teams they are dragged to.
    #[test]
    fn a_phones_seats_are_low_cards_with_controls_for_a_finger() {
        let phone = Viewport {
            input: crate::shellkit::InputClass::Touch,
            ..Viewport::desktop(1039., 480.)
        };
        let phone = ShellMetrics::of(phone, TextSize::M);
        assert_eq!(phone.frame, ShellFrame::Phone);
        for count in [2, 4, 8] {
            let (mut app, hit) = room_at(true, phone, count);
            let world = app.world_mut();
            let mut controls =
                world.query::<(&Press, &ComputedNode, &bevy::ui::UiGlobalTransform)>();
            // Four seats and the bar between them stand whole between the
            // room's title and the window's foot.
            let mut cards = world.query_filtered::<Entity, With<crate::social::window::RoomSeat>>();
            let cards: Vec<_> = (cards.iter(world))
                .map(|e| crate::shellkit::header::testing::bounds(world, e))
                .collect();
            let top = cards.iter().map(|c| c.min.y).fold(f32::MAX, f32::min);
            let foot = cards.iter().map(|c| c.max.y).fold(0., f32::max);
            assert!(count > 4 || foot - top <= 346., "{count}: {}", foot - top);
            let mut bounds = |press: Press| {
                let (_, node, pose) = controls
                    .iter(world)
                    .find(|(p, ..)| **p == press)
                    .unwrap_or_else(|| panic!("{count} seats have no {press:?}"));
                Rect::from_center_size(pose.translation, node.size())
            };
            for at in 0..count {
                let row = [
                    bounds(Press::Room(RoomPress::Position(at))),
                    bounds(Press::Room(RoomPress::Places(places::Action::Inspect(at)))),
                    bounds(Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(at)))),
                ];
                for (i, one) in row.iter().enumerate() {
                    // Its edges stand on whole pixels, and `hit` need not.
                    let least = one.width().min(one.height());
                    assert!(least >= hit - 1., "{count} seats, {at}: {one:?}");
                    for two in &row[i + 1..] {
                        let shared = one.intersect(*two).size().min_element();
                        assert!(shared <= 1., "{count} seats, {at}: {one:?} {two:?}");
                    }
                }
            }
            let team = bounds(Press::Room(RoomPress::TeamTarget(1)));
            assert!(team.width() >= hit && team.height() >= hit, "{team:?}");
            // What a header and the room's own bar leave of 480, less the row
            // for the deck under the last name in sight.
            let deck = bounds(Press::Room(RoomPress::RoomDeckPicker(0)));
            assert!(deck.width() >= hit && deck.height() >= hit, "{deck:?}");
            let last = bounds(Press::Room(RoomPress::Position(count.min(4) - 1)));
            let foot = last.max.y + deck.height() + 6.;
            assert!(foot.max(team.max.y) <= 340., "{count}: {last:?} {team:?}");
        }
    }

    #[test]
    fn guest_can_inspect_change_seats_pick_a_deck_and_ready_without_overlapping_hits() {
        let (mut app, hit) = full_room(false);
        let world = app.world_mut();
        let mut controls = world.query::<(&Press, &ComputedNode, &bevy::ui::UiGlobalTransform)>();
        let mut bounds = |action| {
            let (_, node, pose) = controls
                .iter(world)
                .find(|(p, ..)| **p == Press::Room(action))
                .expect("guest control");
            Rect::from_center_size(pose.translation, node.size())
        };
        let map = bounds(RoomPress::Places(places::Action::Inspect(0)));
        let inspect = bounds(RoomPress::Inspect(0));
        let pick = bounds(RoomPress::RoomDeckPicker(0));
        let ready = bounds(RoomPress::Ready(0, true));
        assert!(inspect.width() >= hit && inspect.height() >= hit);
        assert!(map.max.x <= inspect.min.x, "{map:?} {inspect:?}");
        assert!(pick.max.y <= ready.min.y, "{pick:?} {ready:?}");
    }

    #[test]
    fn long_names_and_eight_teams_share_two_aligned_rows() {
        let (mut app, hit) = full_room(true);
        let world = app.world_mut();
        let mut controls = world.query::<(&Press, &ChildOf, &bevy::ui::UiGlobalTransform)>();
        let mut chairs = [Rect::default(); 8];
        for (press, parent, pose) in controls.iter(world) {
            if let Press::Room(RoomPress::Inspect(at)) = press {
                let seat = world.get::<ChildOf>(parent.parent()).unwrap().parent();
                let center = world
                    .get::<bevy::ui::UiGlobalTransform>(seat)
                    .unwrap()
                    .translation;
                let size = world.get::<ComputedNode>(seat).unwrap().size();
                assert!((pose.translation.x - center.x).abs() <= 1.);
                chairs[usize::from(*at)] = Rect::from_center_size(center, size);
            }
        }
        for (i, chair) in chairs.iter().enumerate() {
            assert!(chair.width() > 200. && chair.height() > 150., "{chair:?}");
            assert!((chair.height() - chairs[0].height()).abs() <= 1.);
            assert!((chair.width() - chairs[0].width()).abs() <= 1.);
            assert!((chair.center().x - chairs[7 - i].center().x).abs() <= 1.);
            assert!((chair.min.y - chairs[(i / 4) * 4].min.y).abs() <= 1.);
        }
        assert!(chairs[4].min.y - chairs[0].max.y >= hit);
    }

    /// In a low window two rows of seats and what stands between them take the
    /// height that is left above five lines of chat, and nothing of a card is
    /// cut or hangs over another part of it.
    #[test]
    fn low_cards_hold_all_their_controls_in_the_height_above_the_chat() {
        let m = ShellMetrics::of(Viewport::desktop(1280., 720.), TextSize::M);
        for (host, count) in [(true, 8), (false, 8), (true, 5)] {
            let (mut app, _) = room_at(host, m, count);
            let world = app.world_mut();
            let at = |world: &World, e| crate::shellkit::header::testing::bounds(world, e);
            let mut cards = world.query_filtered::<Entity, With<crate::social::window::RoomSeat>>();
            let cards: Vec<_> = cards.iter(world).map(|e| (e, at(world, e))).collect();
            assert_eq!(cards.len(), usize::from(count));
            let top = cards.iter().map(|c| c.1.min.y).fold(f32::MAX, f32::min);
            let foot = cards.iter().map(|c| c.1.max.y).fold(0., f32::max);
            assert!(foot - top <= 306., "{host} {count}: {}", foot - top);
            let mut controls = world.query::<(Entity, &Press)>();
            let controls: Vec<_> = controls.iter(world).map(|(e, p)| (e, *p)).collect();
            for (card, area) in cards {
                let mut inside: Vec<(Press, Rect)> = Vec::new();
                for &(control, press) in &controls {
                    let mut up = control;
                    while up != card
                        && let Some(parent) = world.get::<ChildOf>(up)
                    {
                        up = parent.parent();
                    }
                    if up == card {
                        inside.push((press, at(world, control)));
                    }
                }
                // A guest has only a chair's place on the map and its player.
                let least = if host { 3 } else { 2 };
                assert!(inside.len() >= least, "{host} {count}: {inside:?}");
                for (n, (press, control)) in inside.iter().enumerate() {
                    let whole = area.contains(control.min) && area.contains(control.max);
                    assert!(whole, "{press:?} {control:?} leaves {area:?}");
                    // The card's own press lies under all the others.
                    let under = |p: &Press| matches!(p, Press::Room(RoomPress::Inspect(_)));
                    for (other, beside) in &inside[..n] {
                        let apart = control.intersect(*beside).size().min_element() <= 0.5;
                        assert!(
                            apart || under(press) || under(other),
                            "{press:?} {control:?} over {other:?} {beside:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn duels_and_multiplayer_tables_keep_equal_tiles_and_a_centred_last_row() {
        let m = ShellMetrics::of(Viewport::desktop(1280., 1080.), TextSize::M);
        for count in 2..=8 {
            let (mut app, _) = room_at(true, m, count);
            let world = app.world_mut();
            let mut query = world.query::<(&Press, &ChildOf)>();
            let mut seats = vec![Rect::default(); usize::from(count)];
            for (press, parent) in query.iter(world) {
                if let Press::Room(RoomPress::Inspect(at)) = press {
                    let card = world.get::<ChildOf>(parent.parent()).unwrap().parent();
                    let location = world.get::<bevy::ui::UiGlobalTransform>(card).unwrap();
                    let size = world.get::<ComputedNode>(card).unwrap().size();
                    seats[usize::from(*at)] = Rect::from_center_size(location.translation, size);
                }
            }
            for seat in &seats {
                assert!(
                    seat.width() > 200. && seat.height() > 150.,
                    "{count}: {seat:?}"
                );
                assert!((seat.height() - seats[0].height()).abs() <= 1.);
                assert!((seat.width() - seats[0].width()).abs() <= 1.);
            }
            for row in arcs(seats.len(), 4) {
                let first = seats[row[0]];
                let last = seats[row[row.len() - 1]];
                assert!(
                    (f32::midpoint(first.min.x, last.max.x) - 450.).abs() <= 1.,
                    "{count}: {seats:?}"
                );
            }
        }
    }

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
