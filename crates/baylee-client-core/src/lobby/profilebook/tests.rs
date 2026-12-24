use super::*;

fn block(side: Side, head: f32, rows: &[f32]) -> Block {
    Block {
        side,
        head,
        rows: rows.to_vec(),
        gap: 10.0,
    }
}

#[test]
fn six_bookmarks_for_the_owner_four_for_a_visitor_and_none_overlap() {
    for owner in [true, false] {
        let tabs: Vec<Area> = Chapter::tabs(owner)
            .iter()
            .map(|c| tab(*c, owner, false).expect("a bookmark"))
            .collect();
        assert_eq!(tabs.len(), if owner { 6 } else { 4 });
        for pair in tabs.windows(2) {
            assert!(pair[0].x1 < pair[1].x0, "{pair:?}");
        }
        let half = tabs.len() / 2;
        assert!(tabs[half - 1].x1 < LEFT_PAPER.x1 && tabs[half].x0 > RIGHT_PAPER.x0);
    }
    assert_eq!(tab(Chapter::Look, false, false), None);
    let (open, shut) = (
        tab(Chapter::Ranked, true, true).expect("one"),
        tab(Chapter::Ranked, true, false).expect("one"),
    );
    assert!(open.y0 < shut.y0 && (open.y1 - shut.y1).abs() < f32::EPSILON);
    assert!((open.x0 - 29.96).abs() < 0.01);
}

#[test]
fn a_spread_keeps_each_block_on_its_side_and_goes_on_on_the_next_leaf() {
    let blocks = [
        block(Side::Left, 20.0, &[30.0, 30.0]),
        block(Side::Right, 20.0, &[50.0, 50.0]),
        block(Side::Left, 20.0, &[30.0]),
    ];
    let leaves = flow(&blocks, Flow::Spread(100.0));
    assert_eq!(leaves.len(), 2);
    let on = |leaf: usize| -> Vec<(usize, Option<usize>, usize, f32)> {
        leaves[leaf]
            .iter()
            .map(|p| (p.block, p.row, p.column, p.y))
            .collect()
    };
    assert_eq!(
        on(0),
        [
            (0, None, 0, 0.0),
            (0, Some(0), 0, 20.0),
            (0, Some(1), 0, 50.0),
            (1, None, 1, 0.0),
            (1, Some(0), 1, 20.0),
        ]
    );
    // The right block's second row stands under its heading again; the third
    // block goes whole, as its heading would have stood alone.
    assert_eq!(
        on(1),
        [
            (1, None, 1, 0.0),
            (1, Some(1), 1, 20.0),
            (2, None, 0, 0.0),
            (2, Some(0), 0, 20.0),
        ]
    );
}

#[test]
fn small_pages_take_the_same_blocks_in_reading_order() {
    let blocks = [
        block(Side::Left, 20.0, &[30.0, 30.0]),
        block(Side::Right, 0.0, &[40.0]),
        block(Side::Left, 20.0, &[30.0]),
    ];
    let order = |columns| -> Vec<(usize, usize, usize)> {
        flow(&blocks, Flow::Pages(columns, 100.0))
            .iter()
            .enumerate()
            .flat_map(|(leaf, placed)| {
                placed
                    .iter()
                    .filter(|p| p.row == Some(0))
                    .map(move |p| (leaf, p.column, p.block))
            })
            .collect()
    };
    assert_eq!(order(1), [(0, 0, 0), (1, 0, 1), (1, 0, 2)]);
    assert_eq!(order(2), [(0, 0, 0), (0, 1, 1), (0, 1, 2)]);
    assert_eq!(flow(&[], Flow::Pages(1, 100.0)), [Leaf::new()]);
    // One row taller than a page still stands, alone.
    let tall = flow(
        &[block(Side::Left, 20.0, &[10.0, 500.0, 10.0])],
        Flow::Pages(1, 100.0),
    );
    assert_eq!(tall.len(), 3);
}

#[test]
fn an_arrow_leads_straight_ahead_before_aside() {
    // Two bookmarks, a column of three on the left page, one on the right.
    let spots = [
        Area::of(20.0, 0.0, 30.0, 5.0),
        Area::of(55.0, 0.0, 65.0, 5.0),
        Area::of(20.0, 10.0, 45.0, 15.0),
        Area::of(20.0, 16.0, 30.0, 20.0),
        Area::of(20.0, 21.0, 45.0, 25.0),
        Area::of(55.0, 17.0, 75.0, 30.0),
    ];
    let to = |from, heading| reach(&spots, from, heading);
    assert_eq!(to(0, Heading::Down), Some(2));
    assert_eq!(to(2, Heading::Down), Some(3));
    assert_eq!(to(3, Heading::Down), Some(4));
    assert_eq!(to(2, Heading::Up), Some(0));
    assert_eq!(to(5, Heading::Up), Some(1));
    assert_eq!(to(3, Heading::Right), Some(5));
    assert_eq!(to(5, Heading::Left), Some(4));
    assert_eq!(to(0, Heading::Right), Some(1));
    assert_eq!(to(0, Heading::Up), None);
    assert_eq!(to(9, Heading::Up), None);
}

/// Lets time pass in frames of 60 Hz, and counts the paper's sounds.
fn pass(book: &mut Turner, seconds: f32) -> usize {
    let mut sounds = 0;
    let mut left = seconds;
    while left > 0.0 {
        sounds += usize::from(book.tick(left.min(1.0 / 60.0)));
        left -= 1.0 / 60.0;
    }
    sounds
}

#[test]
fn a_leaf_turns_blank_and_the_new_ink_comes_with_its_end() {
    let mut book = Turner::open(0);
    assert!(book.resting() && book.look().ink == Ink::Dry);
    assert!(book.go(1, Style::Leaf), "the paper sounds once");
    assert!(!book.go(1, Style::Leaf), "and not again for the same wish");
    pass(&mut book, 0.03);
    assert!(matches!(book.look().ink, Ink::Going(left) if left > 0.2 && left < 0.8));
    pass(&mut book, 0.18);
    let half = book.look();
    assert_eq!(
        (half.shows, half.ink, half.leaves.len()),
        (0, Ink::Blank, 1)
    );
    assert!((half.leaves[0].over - 0.5).abs() < 0.12, "{half:?}");
    pass(&mut book, 0.13);
    let late = book.look();
    assert_eq!(late.shows, 1);
    assert!(matches!(late.ink, Ink::Coming(_)) && !late.leaves.is_empty());
    pass(&mut book, 1.0);
    assert!(book.resting());
    assert_eq!((book.look().shows, book.look().ink), (1, Ink::Dry));
}

#[test]
fn going_back_turns_the_leaf_from_left_to_right() {
    let mut book = Turner::open(2);
    book.go(1, Style::Leaf);
    pass(&mut book, 0.1);
    assert!(book.look().leaves[0].over > 0.8);
    pass(&mut book, 0.25);
    assert!(book.look().leaves[0].over < 0.2);
}

#[test]
fn a_far_bookmark_sends_several_leaves_and_is_there_within_two_thirds_of_a_second() {
    for (to, within) in [(2, 0.39), (5, 0.60), (9, 0.60)] {
        let mut book = Turner::open(0);
        assert!(book.go(to, Style::Leaf));
        pass(&mut book, 0.2);
        assert!(book.look().leaves.len() >= 2);
        assert_eq!(book.look().ink, Ink::Blank);
        assert_eq!(pass(&mut book, within - 0.2), 0, "one sound for all");
        assert!(book.look().leaves.is_empty(), "{to}: {:?}", book.look());
        assert_eq!(book.look().shows, to);
    }
}

#[test]
fn a_new_wish_finishes_a_leaf_past_half_and_sends_back_one_before() {
    let mut early = Turner::open(0);
    early.go(1, Style::Leaf);
    pass(&mut early, 0.1);
    let before = early.look().leaves[0].over;
    assert!(!early.go(3, Style::Leaf), "the paper sounds when it begins");
    pass(&mut early, 0.05);
    assert!(early.look().leaves[0].over < before);
    assert_eq!(pass(&mut early, 0.1), 1);
    assert_eq!((early.goal(), early.look().shows), (3, 0));
    pass(&mut early, 2.0);
    assert_eq!(early.look().shows, 3);

    let mut late = Turner::open(0);
    late.go(1, Style::Leaf);
    pass(&mut late, 0.26);
    late.go(2, Style::Leaf);
    late.go(0, Style::Leaf);
    assert_eq!(late.goal(), 0, "one wish is kept, the latest");
    assert_eq!(pass(&mut late, 0.2), 1, "it lies on 1 and turns back to 0");
    pass(&mut late, 2.0);
    assert_eq!((late.look().shows, late.resting()), (0, true));

    // Wishing back to where it came from, before half, needs no new turn.
    let mut back = Turner::open(4);
    back.go(5, Style::Leaf);
    pass(&mut back, 0.1);
    back.go(4, Style::Leaf);
    assert_eq!(pass(&mut back, 2.0), 0);
    assert_eq!((back.look().shows, back.resting()), (4, true));
}

#[test]
fn less_motion_fades_and_a_small_window_slides() {
    let mut fade = Turner::open(0);
    assert!(fade.go(3, Style::Fade), "the sound stays");
    pass(&mut fade, 0.06);
    let look = fade.look();
    assert!(look.leaves.is_empty() && look.slide.is_none());
    assert!(matches!(look.ink, Ink::Going(_)) && look.shows == 0);
    pass(&mut fade, 0.09);
    assert!(matches!(fade.look().ink, Ink::Coming(_)) && fade.look().shows == 3);

    let mut slide = Turner::open(0);
    slide.go(1, Style::Slide);
    pass(&mut slide, 0.12);
    let (moves, lies, off) = slide.look().slide.expect("a slide");
    assert_eq!((moves, lies), (0, 1));
    assert!(off > 0.3 && off < 0.7);
    pass(&mut slide, 0.2);
    assert!(slide.resting() && slide.look().shows == 1);
    slide.go(0, Style::Slide);
    pass(&mut slide, 0.02);
    let (moves, lies, off) = slide.look().slide.expect("a slide back");
    assert_eq!((moves, lies), (0, 1));
    assert!(off > 0.9, "the page before comes in from the left");
}

#[test]
fn a_block_that_fits_a_page_is_not_torn() {
    let blocks = [
        block(Side::Left, 20.0, &[40.0]),
        block(Side::Left, 20.0, &[10.0, 10.0]),
        block(Side::Left, 20.0, &[30.0, 30.0, 30.0]),
    ];
    let leaves = flow(&blocks, Flow::Pages(1, 100.0));
    let on = |leaf: usize| -> Vec<(usize, Option<usize>)> {
        leaves[leaf].iter().map(|p| (p.block, p.row)).collect()
    };
    assert_eq!(
        on(0),
        [(0, None), (0, Some(0))],
        "40 are left, 40 and a gap are needed"
    );
    assert_eq!(on(1)[..3], [(1, None), (1, Some(0)), (1, Some(1))]);
    // Taller than a page by itself: it starts where there is room for its
    // first line and goes on under its heading.
    assert_eq!(on(1)[3..], [(2, None), (2, Some(0))]);
    assert_eq!(on(2), [(2, None), (2, Some(1)), (2, Some(2))]);
}

#[test]
fn the_ribbon_takes_from_the_right_page_only_where_it_lies() {
    assert!(ribbon_left(70.0) > RIGHT.x1, "above it a line is whole");
    let mut last = f32::MAX;
    for tenth in 700_u16..=900 {
        let x = ribbon_left(f32::from(tenth) / 10.0);
        assert!(x <= last, "it only comes further in");
        last = x;
    }
    assert!(
        ribbon_left(RIGHT.y1) > RIGHT.x0 + 16.0,
        "and leaves room to write"
    );
}
