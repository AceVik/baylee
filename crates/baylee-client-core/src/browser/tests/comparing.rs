use super::*;

fn piles() -> PlayerView {
    ViewBuilder::new(2)
        .with_graveyard(
            0,
            vec![
                printed(1, 0, "Forest", 1),
                printed(2, 0, "Island", 2),
                printed(3, 0, "Mountain", 3),
            ],
        )
        .with_graveyard(
            1,
            vec![printed(4, 1, "Swamp", 4), printed(5, 1, "Plains", 5)],
        )
        .build()
}

fn question() -> Interaction {
    Interaction::new(
        Pending::ChooseCards {
            player: me(),
            options: vec![obj(1), obj(3)],
            min: 1,
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        },
        me(),
    )
}

fn gather(browser: &mut Browser, view: &PlayerView, ids: &[u32]) {
    browser.toggle_compare();
    for id in ids {
        if browser.compares() {
            browser.compare_further();
        }
        browser.compare_card(view, obj(*id));
    }
}

#[test]
fn the_offer_needs_two_distinct_faces_and_never_an_order() {
    let mut view = piles();
    let mut b = Browser::new();
    b.open();
    let ids = [obj(1), obj(2)];
    assert!(b.offers_compare(&view, None, ids));
    assert!(!b.offers_compare(&view, None, [ids[0]; 2]));
    assert!(!b.offers_compare(&view, None, [ids[1]]));
    let order = Interaction::new(put_back(ids.to_vec()), me());
    assert!(!b.offers_compare(&view, Some(&order), ids));
    view.graveyards[0][0].status = baylee_view::ObjectStatus::FACE_DOWN;
    assert!(!b.offers_compare(&view, None, ids));
    view.graveyards[0][0].status = baylee_view::ObjectStatus::NONE;
    view.graveyards[0][0].card = None;
    assert!(!b.offers_compare(&view, None, ids));
    gather(&mut b, &view, &[1, 2, 99]);
    assert!(b.gathers());
    assert_eq!(b.compared(), [obj(2)]);
    b.compare_card(&view, obj(2));
    assert!(b.compared().is_empty());
    assert!(b.offers_compare(&view, None, []));
}

#[test]
fn the_comparison_keeps_its_order_across_piles_and_survives_only_while_visible() {
    let mut view = piles();
    let mut b = Browser::new();
    b.open();
    gather(&mut b, &view, &[4, 3, 1, 2, 5]);
    assert!(b.compares());
    assert_eq!(b.compared(), [obj(4), obj(3), obj(1), obj(2)]);
    b.show(Some(BrowseZone::Graveyard(me())));
    b.start_typing();
    b.gesture(crate::cardsearch::Gesture::Insert("nothing".into()));
    assert!(b.rows(&view, None, Names::projected()).is_empty());
    let drawn = |b: &Browser, view: &PlayerView| {
        b.compared_rows(view, None, Names::projected())
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(drawn(&b, &view), b.compared());
    view.graveyards[1].remove(0);
    view.graveyards[0][2].card = None;
    assert_eq!(drawn(&b, &view), [obj(1), obj(2)]);
    b.saw_reveal(&view);
    assert_eq!(b.compared(), [obj(1), obj(2)]);
    view.graveyards[0].remove(0);
    b.saw_reveal(&view);
    assert!(b.compared().is_empty());
    assert!(!b.gathers() && !b.compares());
}

#[test]
fn gathering_separates_equal_prints_and_the_comparison_takes_the_exact_copy() {
    let view = ViewBuilder::new(2)
        .with_graveyard(
            0,
            vec![printed(1, 0, "Forest", 1), printed(2, 0, "Forest", 1)],
        )
        .build();
    let mut b = Browser::new();
    b.open();
    b.sort_by(SortKey::Name);
    let mut copies = b.copies(&view, None, obj(2));
    copies.sort_unstable();
    assert_eq!(copies, [obj(1), obj(2)]);
    b.toggle_compare();
    assert_eq!(b.copies(&view, None, obj(2)), [obj(2)]);
    b.compare_card(&view, obj(2));
    b.compare_card(&view, obj(1));
    assert!(b.compares());
    assert_eq!(b.copies(&view, None, obj(2)), [obj(2)]);
    b.end_compare();
    b.remove_compared(obj(2));
    assert!(!b.gathers());
}

#[test]
fn one_left_gathers_again_and_a_phone_has_room_for_two() {
    let view = piles();
    let mut b = Browser::new();
    b.open();
    gather(&mut b, &view, &[1, 2, 3]);
    b.fit_lists(true, false);
    assert_eq!(b.compared(), [obj(1), obj(2)]);
    b.compare_further();
    assert!(b.compares());
    b.remove_compared(obj(2));
    assert!(b.gathers());
    b.compare_card(&view, obj(3));
    assert!(b.compares());
    b.toggle_compare();
    assert!(!b.end_compare());
    gather(&mut b, &view, &[3, 4]);
    b.put_down();
    assert!(b.compared().is_empty());
}

#[test]
fn putting_aside_keeps_the_comparison_but_another_question_does_not() {
    let view = piles();
    let mut b = Browser::new();
    let asked = question();
    b.follow(&view, Some(&asked));
    gather(&mut b, &view, &[3, 1]);
    b.put_down();
    assert!(b.is_put_aside() && b.compares());
    b.toggle_by_hand();
    assert_eq!(b.compared(), [obj(3), obj(1)]);
    b.follow(&view, Some(&question()));
    assert!(b.compared().is_empty());
    gather(&mut b, &view, &[2]);
    b.follow(&view, None);
    assert!(!b.gathers());
    assert!(b.compared().is_empty());
}

#[test]
fn two_lists_keep_the_question_first_and_the_other_pile_readable() {
    let view = piles();
    let mut b = Browser::new();
    let asked = question();
    let mine = BrowseZone::Graveyard(me());
    let theirs = BrowseZone::Graveyard(PlayerId::new(1));
    b.follow(&view, Some(&asked));
    assert_eq!(b.two_piles(), None);
    b.show(Some(theirs));
    assert_eq!(b.sides(), Some([mine, theirs]));
    assert_eq!(b.alone(), None);
    let rows = b.rows(&view, Some(&asked), Names::projected());
    assert_eq!(rows.len(), 5);
    for row in &rows {
        assert_eq!(
            row.standing.selectable,
            asked.selectable().contains(&row.id)
        );
    }
    assert_eq!(b.pointed_pile(&view), Some(mine));
    b.point_out(obj(4));
    assert_eq!(b.pointed_pile(&view), Some(theirs));
    gather(&mut b, &view, &[4, 1]);
    let read = b.compared_rows(&view, Some(&asked), Names::projected());
    assert!(!read[0].standing.selectable && read[1].standing.selectable);
    b.toggle_sides();
    assert_eq!(b.alone(), Some(theirs));
    assert!(!b.shows(mine));
    b.toggle_sides();
    assert!(b.shows(mine) && b.shows(theirs));
}

#[test]
fn exactly_two_ticks_can_split_where_there_is_room() {
    let mut b = Browser::new();
    b.open();
    let mine = BrowseZone::Graveyard(me());
    let theirs = BrowseZone::Graveyard(PlayerId::new(1));
    b.tick(theirs);
    assert_eq!(b.two_piles(), None);
    b.tick(mine);
    assert_eq!(b.sides(), Some([mine, theirs]));
    for (phone, column) in [(true, false), (false, true)] {
        b.fit_lists(phone, column);
        assert_eq!(b.two_piles(), None);
        assert_eq!(b.sides(), None);
        assert!(b.shows(mine) && b.shows(theirs));
    }
    b.fit_lists(false, false);
    assert_eq!(b.sides(), Some([mine, theirs]));
    b.tick(BrowseZone::Stack);
    assert_eq!(b.two_piles(), None);
}
