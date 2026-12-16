use super::{PlayerId, Seat, TableLayout, grounds_overlap};

#[test]
fn all_ordered_team_sizes_have_disjoint_boards_from_three_to_eight() {
    // A bit between consecutive seats starts a new side. Enumerating all
    // cuts covers each ordered partition, including six versus one versus
    // one and eight separate one-player teams.
    for n in 3..=8u8 {
        for cuts in 1..(1u8 << (n - 1)) {
            let mut team = 0;
            let seats: Vec<_> = (0..n)
                .map(|id| {
                    if id > 0 && cuts & (1 << (id - 1)) != 0 {
                        team += 1;
                    }
                    Seat::on(PlayerId::new(id), Some(team))
                })
                .collect();
            for aspect in [1.78, 2.98] {
                let table = TableLayout::playing_ring(&seats, aspect, 1);
                assert_eq!(table.slots.len(), seats.len());
                for (i, seat) in table.slots.iter().enumerate() {
                    assert_eq!(seat.player, seats[i].player);
                    assert!(seat.center.is_finite() && !seat.parked);
                    for peer in &table.slots[..i] {
                        assert!(
                            !grounds_overlap(seat, peer),
                            "{n} {cuts:b} {aspect}: {seat:?} {peer:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn landscape_keeps_three_teams_in_distinct_runs_without_empty_flanks() {
    for n in 6..=7 {
        let seats = (0..n)
            .map(|i| Seat::on(PlayerId::new(i), Some(i % 3)))
            .collect::<Vec<_>>();
        let laptop = TableLayout::playing_ring(&seats, 2.06, 1);
        assert!(laptop.slots.iter().any(|s| s.facing.sin().abs() > 0.25));
        let table = TableLayout::playing_ring(&seats, 3., 1);
        assert!(table.keeps_clear());
        let player = |index: usize| table.slots[index];
        for i in 0..seats.len() {
            let seat = player(i);
            assert!(seat.facing.sin().abs() < 1e-4);
            assert!((seat.angle - player(i % 3).angle).abs() < 1e-4);
        }
        let ally_gap = player(1).center.distance(player(4).center);
        let team_gap = [1, 4]
            .into_iter()
            .flat_map(|i| [2, 5].map(|j| player(i).center.distance(player(j).center)))
            .fold(f32::INFINITY, f32::min);
        assert!(team_gap > ally_gap + 1.);
        assert!(player(1).center.x < 0. && player(2).center.x > 0.);
    }
}

#[test]
fn a_ring_grows_in_steps_up_to_the_full_board_width() {
    for n in 3..=8 {
        let seats = (0..n)
            .map(|i| Seat::alone(PlayerId::new(i)))
            .collect::<Vec<_>>();
        let table = |groups| TableLayout::playing_ring(&seats, 2., groups);
        assert_eq!(table(0), table(8));
        assert!(table(8).slots[0].lane_width() < table(16).slots[0].lane_width());
        // Full, every board is a duel's, as `seated` lays it; the shape is
        // the one the ring kept (`a_growing_board_keeps_the_table_s_shape`).
        let full = TableLayout::seated(&seats, 2., None);
        let width = table(usize::MAX).slots[0].lane_width();
        assert!(
            (width - full.slots[0].lane_width()).abs() < 1e-4,
            "{n}: {width}"
        );
    }
}

/// The busiest row widens the boards and never moves a seat to another
/// edge or turns a board (reports 01a27b44d4ec and 01a27b892711): five
/// seats on a 1920 × 1009 window went from three boards along the near
/// edge to two turned flanks at thirteen groups, mid-game. Every seat
/// count and team cut, from a phone's aspect to an ultrawide's.
#[test]
fn a_growing_board_keeps_the_table_s_shape() {
    let facings = |table: &TableLayout| {
        table
            .slots
            .iter()
            .map(|s| (s.player, (s.facing * 1e3).round()))
            .collect::<Vec<_>>()
    };
    for n in 3..=8u8 {
        for teams in [0, 2, 3] {
            let seats: Vec<_> = (0..n)
                .map(|i| Seat::on(PlayerId::new(i), (teams > 0).then(|| i % teams)))
                .collect();
            for aspect in [1.33, 1.78, 2.06, 2.38, 2.46, 3.0] {
                let opening = TableLayout::playing_ring(&seats, aspect, 1);
                for busiest in [8, 9, 12, 13, 16, 17, 20, 21, 24, 40] {
                    let grown = TableLayout::playing_ring(&seats, aspect, busiest);
                    assert_eq!(
                        facings(&grown),
                        facings(&opening),
                        "{n} seats, teams {teams}, aspect {aspect}, {busiest} groups"
                    );
                }
            }
        }
    }
}

/// The two reports' own table: five seats playing for themselves on the
/// reporter's window (1920 × 1009 less the hand zone), where the shape kept
/// is the opening's three boards along the near edge.
#[test]
fn five_seats_on_a_desktop_keep_three_boards_along_the_near_edge() {
    let seats: Vec<_> = (0..5).map(|i| Seat::alone(PlayerId::new(i))).collect();
    for busiest in [1, 13, 24] {
        let table = TableLayout::playing_ring(&seats, 2.38, busiest);
        let near = table.slots.iter().filter(|s| s.facing.abs() < 1e-3).count();
        assert_eq!(near, 3, "{busiest} groups: {:?}", table.slots);
    }
}
