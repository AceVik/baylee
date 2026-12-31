use super::{NARROWEST, PackLayout, RATIO, Step, WIDEST};

fn grid(count: usize, width: f32, height: f32, gap: f32) -> (usize, usize, f32, f32) {
    match PackLayout::of(count, width, height, gap, false) {
        layout @ PackLayout::Grid {
            columns,
            rows,
            width,
        } => (columns, rows, width, layout.height()),
        PackLayout::Row { .. } => panic!("{count} cards in {width}x{height} went into a row"),
    }
}

/// The design's table (`docs/client-lobby/play.md` §"Booster draft"),
/// within its four pixels.
#[test]
fn a_pack_has_the_sizes_of_the_design() {
    for (area, count, columns, rows, width, height) in [
        ((1488.0, 864.0), 15, 5, 3, 200.0, 280.0),
        // Two full rows of seven are a little larger than three with a gap.
        ((1488.0, 864.0), 14, 7, 2, 200.0, 280.0),
        ((1488.0, 864.0), 8, 4, 2, 260.0, 363.0),
        ((932.0, 544.0), 15, 5, 3, 124.0, 173.0),
        ((932.0, 544.0), 14, 5, 3, 124.0, 173.0),
        ((932.0, 544.0), 8, 4, 2, 190.0, 266.0),
    ] {
        let (c, r, w, h) = grid(count, area.0, area.1, 12.0);
        assert_eq!((c, r), (columns, rows), "{count} in {area:?}");
        assert!((w - width).abs() <= 4.0, "{count} in {area:?}: {w} wide");
        assert!((h - height).abs() <= 4.0, "{count} in {area:?}: {h} high");
    }
    let phone = PackLayout::of(15, 828.0, 262.0, 8.0, true);
    assert!(phone.sideways());
    assert!((phone.width() - 188.0).abs() <= 4.0, "{phone:?}");
}

/// Whatever the window, all the cards are inside it, or the row is used.
#[test]
fn no_card_of_a_pack_stands_outside_its_area() {
    for width in (300..2600).step_by(37) {
        for height in (200..1500).step_by(41) {
            for count in 1..=20 {
                let (w, h, gap) = (width as f32, height as f32, 12.0);
                let layout = PackLayout::of(count, w, h, gap, false);
                assert!(layout.width() <= WIDEST);
                if let PackLayout::Grid { columns, rows, .. } = layout {
                    assert!(layout.width() >= NARROWEST);
                    assert!(columns * rows >= count && columns * (rows - 1) < count);
                    let across = layout.width() * columns as f32 + gap * (columns as f32 - 1.0);
                    let down = layout.height() * rows as f32 + gap * (rows as f32 - 1.0);
                    assert!(across <= w + 0.1 && down <= h + 0.1, "{count} in {w}x{h}");
                } else {
                    assert!(layout.height() <= h + 1.5, "{count} in {w}x{h}: {layout:?}");
                }
            }
        }
    }
}

/// A pack shrinks card by card; the cards never do.
#[test]
fn fewer_cards_are_never_smaller() {
    for (w, h) in [(1488.0, 864.0), (932.0, 544.0), (1100.0, 700.0)] {
        let widths: Vec<_> = (1..=15)
            .map(|count| PackLayout::of(count, w, h, 12.0, false).width())
            .collect();
        assert!(widths.is_sorted_by(|a, b| a >= b), "{widths:?}");
    }
}

#[test]
fn arrows_follow_what_is_drawn() {
    // Five, five and four centred under them.
    let pack = PackLayout::Grid {
        columns: 5,
        rows: 3,
        width: 200.0,
    };
    let step = |at, step| pack.step(14, at, step);
    assert_eq!(step(0, Step::Left), 0);
    assert_eq!(step(4, Step::Right), 5);
    assert_eq!(step(13, Step::Right), 13);
    assert_eq!(step(2, Step::Up), 2);
    assert_eq!(step(2, Step::Down), 7);
    assert_eq!(step(5, Step::Down), 10);
    assert_eq!(step(9, Step::Down), 13);
    assert_eq!(step(13, Step::Up), 9);
    assert_eq!(step(11, Step::Down), 11);
    // Every card can be reached and none outside the pack is, along the rows
    // as well as from row to row.
    let reached = |pack: &PackLayout, count: usize, ways: &[Step], from: &[usize]| {
        let mut seen: Vec<_> = from.to_vec();
        let mut at = 0;
        while let Some(&card) = seen.get(at) {
            for way in ways {
                let to = pack.step(count, card, *way);
                if !seen.contains(&to) {
                    seen.push(to);
                }
            }
            at += 1;
        }
        seen.sort_unstable();
        seen
    };
    for count in 1..=20_usize {
        let pack = PackLayout::Grid {
            columns: 6,
            rows: count.div_ceil(6),
            width: 200.0,
        };
        let all: Vec<_> = (0..count).collect();
        assert_eq!(reached(&pack, count, &[Step::Right], &[0]), all);
        assert_eq!(reached(&pack, count, &[Step::Left], &[count - 1]), all);
        let top: Vec<_> = (0..count.min(6)).collect();
        let down = reached(&pack, count, &[Step::Down], &top);
        assert!(down.iter().any(|&at| at / 6 == (count - 1) / 6), "{count}");
        assert!(down.iter().all(|&at| at < count), "{count}");
    }
    let row = PackLayout::Row { width: 188.0 };
    assert_eq!(row.step(3, 1, Step::Down), 2);
    assert_eq!(row.step(3, 1, Step::Up), 0);
    assert!((row.height() - 188.0 / RATIO).abs() < 0.01);
}
