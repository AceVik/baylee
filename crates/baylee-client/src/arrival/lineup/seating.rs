//! Assign seats to the two sides of the loading instrument, never more
//! than four high. A solo player is a side of their own.
use super::Seat;

/// Enumerate at most 128 subsets once, when the roster changes. Prefer
/// keeping complete teams together, then balanced columns, then table order.
/// A split is sometimes unavoidable, e.g. 7–1 or 3–3–2.
pub(super) fn wings(seats: &[Seat]) -> [Vec<usize>; 2] {
    let n = seats.len();
    debug_assert!((1..=8).contains(&n));
    let mut groups = Vec::<u16>::new();
    for (i, seat) in seats.iter().enumerate() {
        if let Some(team) = seat.team
            && let Some(group) = groups
                .iter_mut()
                .find(|g| seats[g.trailing_zeros() as usize].team == Some(team))
        {
            *group |= 1 << i;
        } else {
            groups.push(1 << i);
        }
    }

    // The viewer is first. Keep them on the left even in a mixed group.
    let left = (1..(1u16 << n))
        .step_by(2)
        .filter(|m| {
            let rows = m.count_ones() as usize;
            rows <= 4 && n - rows <= 4 && (n == 1 || rows < n)
        })
        .min_by_key(|&m| {
            let split = groups
                .iter()
                .filter(|&&g| g & m != 0 && g & !m != 0)
                .count();
            let rows = m.count_ones() as usize;
            (split, rows.abs_diff(n - rows), m)
        })
        .unwrap_or(1);
    let mut sides = [Vec::new(), Vec::new()];
    for group in groups {
        for i in 0..n {
            let bit = 1 << i;
            if group & bit != 0 {
                sides[usize::from(left & bit == 0)].push(i);
            }
        }
    }
    sides
}
