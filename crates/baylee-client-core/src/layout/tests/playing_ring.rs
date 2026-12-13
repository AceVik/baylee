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
fn a_ring_grows_in_steps_up_to_the_full_board_width() {
    for n in 3..=8 {
        let seats = (0..n)
            .map(|i| Seat::alone(PlayerId::new(i)))
            .collect::<Vec<_>>();
        let table = |groups| TableLayout::playing_ring(&seats, 2., groups);
        assert_eq!(table(0), table(8));
        assert!(table(8).slots[0].lane_width() < table(16).slots[0].lane_width());
        assert_eq!(table(usize::MAX), TableLayout::seated(&seats, 2., None));
    }
}
