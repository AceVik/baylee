use super::table::{DESK, HANDS, Table, choose, id, scry, table};
use super::*;
use crate::shellkit::InputClass;

fn tap(table: &mut Table, touch: bool, at: Vec2) {
    let mut hand = table.hand(touch);
    hand.presses(&mut table.app, at);
    hand.lets_go(&mut table.app);
    table.wait(120);
}

fn button(table: &mut Table, touch: bool, act: TrayAct) {
    let bounds = |table: &mut Table| table.seen::<TrayAct>(|which| *which == act)[0];
    if matches!(act, TrayAct::Remove(_)) {
        // The name and its cross can be below the fold on a short desk.
        let list = table.seen::<TrayScroll>(|_| true)[0];
        let below = bounds(table).max.y - list.max.y;
        if below > 0.0 {
            let world = table.app.world_mut();
            let mut lists = world.query_filtered::<&mut ScrollPosition, With<TrayScroll>>();
            lists.single_mut(world).unwrap().y += below + TRAY_GAP;
            table.wait(100);
        }
        assert!(list.contains(bounds(table).center()));
    }
    let center = bounds(table).center();
    tap(table, touch, center);
}

#[test]
fn gathering_and_removing_with_mouse_or_finger_never_changes_the_answer() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(4, 4, 2), size, input);
        button(&mut table, touch, TrayAct::Compare);
        assert!(table.duel().browser.gathers());
        for n in 1..=2 {
            let at = table.card(n).center();
            tap(&mut table, touch, at);
            assert!(table.picked().is_empty());
        }
        assert!(table.duel().browser.compares());
        let order = table.app.world().resource::<TrayOrder>();
        assert_eq!(order.cards, [id(1), id(2)]);
        assert_eq!(order.across, 2);
        let more = table.seen::<TrayAct>(|act| *act == TrayAct::MoreCards);
        if size == DESK {
            assert_eq!(more.len(), 1);
            tap(&mut table, touch, more[0].center());
            let at = table.card(3).center();
            tap(&mut table, touch, at);
            assert_eq!(table.duel().browser.compared().len(), 3);
            button(&mut table, touch, TrayAct::Remove(id(3)));
            assert_eq!(table.duel().browser.compared(), [id(1), id(2)]);
        } else {
            assert!(more.is_empty());
        }
        button(&mut table, touch, TrayAct::Remove(id(1)));
        assert!(table.duel().browser.gathers());
        assert_eq!(table.duel().browser.compared(), [id(2)]);
        assert!(table.picked().is_empty());
        table.is_at_rest();
    }
}

#[test]
fn neither_an_order_nor_a_single_card_has_scales() {
    fn check(game: crate::Duel) {
        let mut table = table(game, DESK, InputClass::Pointer);
        assert!(
            table
                .seen::<TrayAct>(|act| matches!(act, TrayAct::Compare | TrayAct::Sides))
                .is_empty()
        );
    }
    check(scry(3));
    check(choose(1, 1, 1));
}

fn looking(view: PlayerView) -> crate::Duel {
    let mut duel = crate::Duel {
        statics: Some(statics()),
        board: Some(baylee_client_core::board::BoardModel::from_view(
            &view,
            baylee_client_core::board::Openings::none(),
            &[],
            crate::cardart::registry(),
        )),
        ..default()
    };
    duel.receive_view(view);
    duel.browser.open();
    duel
}

#[test]
fn looking_in_the_other_pile_leaves_the_question_answerable_only_on_the_left() {
    use baylee_engine::choice::{ChoicePrompt, Pending};
    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(1, 0, "Forest", 1)])
        .with_graveyard(1, vec![printed(2, 1, "Island", 2)])
        .build();
    let mut game = super::table::duel(
        view,
        Pending::ChooseCards {
            player: super::table::ME,
            options: vec![id(1)],
            min: 1,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        },
    );
    game.browser
        .show(Some(BrowseZone::Graveyard(PlayerId::new(1))));
    let mut table = table(game, DESK, InputClass::Pointer);
    let left = table.card(1).center();
    let right = table.card(2).center();
    assert!(left.x < right.x);
    tap(&mut table, false, right);
    assert!(table.picked().is_empty());
    let left = table.card(1).center();
    tap(&mut table, false, left);
    assert_eq!(table.picked(), [1]);
    assert!(table.duel().outbox().is_empty());
}

#[test]
fn two_single_command_zones_share_a_line_and_do_not_scroll() {
    let view = ViewBuilder::new(2)
        .with_command(0, vec![printed(1, 0, "Forest", 1)])
        .with_command(1, vec![printed(2, 1, "Island", 2)])
        .build();
    let mut table = table(looking(view), DESK, InputClass::Pointer);
    let left = table.card(1);
    let right = table.card(2);
    assert!((left.min.y - right.min.y).abs() <= 1.0 && left.max.x < right.min.x);
    let world = table.app.world_mut();
    let mut lists = world.query_filtered::<&ComputedNode, With<TrayScroll>>();
    assert_eq!(lists.iter(world).count(), 2);
    for node in lists.iter(world) {
        assert!(
            node.content_size().y <= node.size().y + 1.0,
            "{:?} in {:?}",
            node.content_size(),
            node.size()
        );
    }
}

#[test]
fn two_scrolled_lists_keep_their_own_places_across_a_redraw() {
    let pile = |first, seat| {
        (first..first + 30)
            .map(|id| printed(id, seat, "Forest", u16::try_from(id).unwrap()))
            .collect()
    };
    let view = ViewBuilder::new(2)
        .with_graveyard(0, pile(1, 0))
        .with_graveyard(1, pile(31, 1))
        .build();
    let mut game = looking(view);
    for seat in 0..=1 {
        game.browser
            .tick(BrowseZone::Graveyard(PlayerId::new(seat)));
    }
    game.browser
        .sort_as(baylee_client_core::browser::SortKey::Place, false);
    let mut table = table(game, DESK, InputClass::Pointer);
    assert_eq!(table.app.world().resource::<TrayOrder>().right, Some(30));
    let scrolls = [32.0, 98.0];
    let world = table.app.world_mut();
    let mut lists = world.query::<(&TrayScroll, &mut ScrollPosition)>();
    for (list, mut at) in lists.iter_mut(world) {
        at.y = scrolls[list.0];
    }
    world.resource_mut::<TrayRevision>().relayout();
    table.wait(120);
    let world = table.app.world_mut();
    assert_eq!(lists.iter(world).count(), 2);
    for (list, at) in lists.iter(world) {
        assert!((at.y - scrolls[list.0]).abs() < 1.0);
    }
    button(&mut table, false, TrayAct::Sides);
    assert_eq!(table.seen::<TrayScroll>(|_| true).len(), 1);
}
