//! Cards carried by a mouse and by a finger.

use super::super::drag::{self, CardGrip, DropGap, TakenGap, TakenTray};
use super::table::{
    BOTTOM, DESK, HANDS, NONE, PHONE, TOP, Table, choose, id, scry, scry_with_room, table,
};
use super::*;
use crate::cardtext::CardTexts;
use crate::hud::ArrangeTray;
use crate::shellkit::InputClass;
use crate::test_hand::{Hand, look_away};
use baylee_client_core::guard::Held;
use bevy::input::keyboard::Key;

/// From one tray to the other: the card is under the pointer, the others have
/// made room and the gap shows where it lands before it is let go of.
#[test]
fn a_card_goes_from_the_top_to_the_bottom() {
    for (size, input, touch) in HANDS {
        let mut table = table(scry(3), size, input);
        let from = table.card(1);
        let below = table.pile(BOTTOM);
        let grab = from.center() + Vec2::new(12.0, -9.0);
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, grab, touch);
        assert!(!table.drag().carries());
        assert_eq!(table.lies(TOP), [1, 2, 3]);
        hand.travels(&mut table.app, below.center());
        table.wait(80);
        assert!(table.drag().carries(), "{size} {input:?}");
        assert_eq!(table.lies(TOP), [2, 3], "{size} {input:?}: while carried");
        assert_eq!(table.lies(BOTTOM), [1]);
        let held = table.card(1);
        let aim = below.center() - Vec2::new(12.0, -9.0);
        assert!(held.center().distance(aim) < 1.0, "{held:?} at {aim}");
        assert!(held.width() > from.width() * 1.04, "it is lifted");
        let gaps = table.seen::<DropGap>(|_| true);
        assert_eq!(gaps.len(), 1);
        assert!(below.contains(gaps[0].center()), "{gaps:?} in {below:?}");
        hand.lets_go(&mut table.app);
        assert_eq!(table.lies(BOTTOM), [1]);
        table.is_at_rest();
        let lies = table.card(1);
        assert!(lies.center().distance(gaps[0].center()) < 1.0);

        // The whole way is one step.
        table
            .app
            .world_mut()
            .resource_mut::<crate::Duel>()
            .building()
            .expect("a draft")
            .undo_last_edit();
        assert_eq!(table.lies(TOP), [1, 2, 3]);
        assert_eq!(table.lies(BOTTOM), NONE);
    }
}

/// Within its tray the card takes the place it is over, back and forth.
#[test]
fn a_card_goes_to_another_place_in_its_tray() {
    for (size, input, touch) in HANDS {
        let mut table = table(scry(4), size, input);
        let places: Vec<Vec2> = (1..=4).map(|n| table.card(n).center()).collect();
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, places[0], touch);
        for (over, expected) in [
            (2, [2, 3, 1, 4]),
            (3, [2, 3, 4, 1]),
            (1, [2, 1, 3, 4]),
            (0, [1, 2, 3, 4]),
            (2, [2, 3, 1, 4]),
        ] {
            hand.travels(&mut table.app, places[over]);
            table.wait(80);
            assert_eq!(table.lies(TOP), expected, "{size} {input:?} over {over}");
        }
        hand.lets_go(&mut table.app);
        assert_eq!(table.lies(TOP), [2, 3, 1, 4]);
        table.is_at_rest();
    }
}

/// Beside every tray, over the shelf's own answers too, it lies again where
/// it lay, and nothing there is pressed.
#[test]
fn a_card_let_go_of_beside_the_trays_goes_back() {
    for (size, input, touch) in HANDS {
        let mut table = table(scry(3), size, input);
        let mut beside: Vec<Vec2> = table
            .seen::<PromptButton>(|_| true)
            .iter()
            .map(Rect::center)
            .collect();
        assert!(!beside.is_empty());
        beside.push(Vec2::new(6.0, size.y / 2.0));
        for out in beside {
            let from = table.card(2).center();
            let below = table.pile(BOTTOM).center();
            let mut hand = table.hand(touch);
            table.takes_hold(&mut hand, from, touch);
            hand.travels(&mut table.app, below);
            table.wait(80);
            assert_eq!(table.lies(BOTTOM), [2]);
            hand.travels(&mut table.app, out);
            table.wait(80);
            assert_eq!(table.lies(TOP), [1, 2, 3], "{size} {input:?} at {out}");
            hand.lets_go(&mut table.app);
            assert_eq!(table.lies(TOP), [1, 2, 3]);
            table.is_at_rest();
            assert!(table.duel().browser.is_open());
            assert!(!table.duel().question_is_aside());
        }
    }
}

/// A pile that holds as many as it may takes no other.
#[test]
fn a_full_pile_makes_no_room() {
    let mut table = table(scry_with_room(3, 1), DESK, InputClass::Pointer);
    for (n, lies) in [(1, vec![1]), (2, vec![1])] {
        let mut hand = table.hand(false);
        let from = table.card(n).center();
        hand.presses(&mut table.app, from);
        let below = table.pile(BOTTOM).center();
        hand.travels(&mut table.app, below);
        table.wait(80);
        hand.lets_go(&mut table.app);
        assert_eq!(table.lies(BOTTOM), lies);
        table.is_at_rest();
    }
    assert_eq!(table.lies(TOP), [2, 3]);
}

/// The ways out of a carry: everything lies as it did, nothing is answered,
/// and what the hand does until it is up is no press.
#[test]
fn a_carry_is_given_up() {
    type Out = fn(&mut Table, &mut Hand);
    let ways: [(&str, Out, bool); 5] = [
        (
            "Esc",
            |table, _| table.key(KeyCode::Escape, Key::Escape),
            false,
        ),
        (
            "the window",
            |table, _| look_away(&mut table.app, table.window),
            false,
        ),
        (
            "a second finger",
            |table, _| {
                let mut other = Hand::finger(table.window, 2);
                other.presses(&mut table.app, Vec2::new(300.0, 300.0));
                other.lets_go(&mut table.app);
            },
            true,
        ),
        (
            "the finger's end",
            |table, hand| hand.is_taken_away(&mut table.app),
            true,
        ),
        (
            "set aside",
            |table, _| {
                let mut duel = table.app.world_mut().resource_mut::<crate::Duel>();
                duel.put_the_sheet_down();
                table.app.update();
            },
            false,
        ),
    ];
    for (size, input, touch) in HANDS {
        for (name, out, only_touch) in ways {
            if only_touch && !touch {
                continue;
            }
            let mut table = table(scry(3), size, input);
            let from = table.card(1).center();
            let below = table.pile(BOTTOM).center();
            let mut hand = table.hand(touch);
            table.takes_hold(&mut hand, from, touch);
            hand.travels(&mut table.app, below);
            table.wait(80);
            assert_eq!(table.lies(BOTTOM), [1], "{name}");
            out(&mut table, &mut hand);
            assert!(!table.drag().carries(), "{name}: {size} {input:?}");
            assert_eq!(table.lies(TOP), [1, 2, 3], "{name}");
            assert_eq!(table.asked().carried(), None, "{name}");
            if name != "the finger's end" {
                hand.travels(&mut table.app, from);
                assert_eq!(table.lies(TOP), [1, 2, 3], "{name}: it stays given up");
                hand.lets_go(&mut table.app);
            }
            table.is_at_rest();
            assert_eq!(
                table.asked().arrangement().expect("an order").held(),
                None,
                "{name}: the end is no tap"
            );
            if name == "Esc" {
                assert!(table.duel().browser.is_open());
                assert!(!table.duel().question_is_aside(), "Esc was the card's");
            }
        }
    }
}

/// A card that glides home from under the mouse is not one the mouse went to:
/// no large card opens where it was let go of.
#[test]
fn a_card_that_glides_home_is_not_read() {
    for beside in [true, false] {
        let mut table = table(scry(3), DESK, InputClass::Pointer);
        let mut prefs = table.app.world_mut().resource_mut::<crate::prefs::Prefs>();
        prefs.edit().reduce_motion = false;
        let from = table.card(1).center();
        let to = if beside {
            Vec2::new(from.x, DESK.y - 8.0)
        } else {
            table.pile(BOTTOM).center()
        };
        let mut hand = table.hand(false);
        table.takes_hold(&mut hand, from, false);
        hand.travels(&mut table.app, to);
        table.wait(700);
        assert!(table.drag().carries());
        table.key(KeyCode::Escape, Key::Escape);
        // The hand is never quite still, and a mouse that moves is listened
        // to.
        let mut read = Vec::new();
        for step in 0..25_u8 {
            if step < 6 {
                hand.goes(&mut table.app, to + Vec2::X * f32::from(step % 2));
            } else {
                table.wait(16);
            }
            read.push(table.duel().hovered.map(ObjectId::slot));
        }
        assert!(
            read.iter().all(Option::is_none),
            "beside {beside}: {read:?}"
        );
    }
}

/// Another question under a card on its way: the card is let go of, and what
/// the hand does until it is up answers nothing.
#[test]
fn another_question_is_not_answered_by_an_old_carry() {
    for (size, input, touch) in HANDS {
        let mut table = table(scry(3), size, input);
        let from = table.card(1).center();
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, from, touch);
        hand.travels(&mut table.app, from + Vec2::new(40.0, 10.0));
        assert!(table.drag().carries());
        let next = scry(5);
        let mut duel = table.app.world_mut().resource_mut::<crate::Duel>();
        duel.receive_view(next.view.expect("a view"));
        let asked = next.interaction.expect("a question");
        duel.receive_choice(asked.pending().clone());
        table.app.update();
        assert!(!table.drag().carries());
        table.wait(60);
        let below = table.pile(BOTTOM).center();
        hand.travels(&mut table.app, below);
        hand.lets_go(&mut table.app);
        assert_eq!(table.lies(TOP), [1, 2, 3, 4, 5]);
        assert_eq!(table.asked().arrangement().expect("an order").held(), None);
        table.is_at_rest();
    }
}

/// A short press is a tap for either hand, and a rest without a way is one
/// too: the card is taken up, and a second one sends it to its place.
#[test]
fn a_tap_is_still_a_tap() {
    for (size, input, touch) in HANDS {
        for rests in [60, 200] {
            let mut table = table(scry(3), size, input);
            let from = table.card(1).center();
            let mut hand = table.hand(touch);
            hand.presses(&mut table.app, from);
            table.wait(rests);
            hand.goes(&mut table.app, from + Vec2::splat(2.0));
            hand.lets_go(&mut table.app);
            table.wait(60);
            let order = table.asked().arrangement().expect("an order");
            assert_eq!(order.held(), Some(id(1)), "{size} {input:?} {rests} ms");
            // The end of the other tray: under the cards it has none.
            let below = table.pile(BOTTOM);
            let mut hand = table.hand(touch);
            hand.presses(&mut table.app, below.center());
            hand.lets_go(&mut table.app);
            table.wait(60);
            assert_eq!(table.lies(BOTTOM), [1], "{size} {input:?} {rests} ms");
            table.is_at_rest();
        }
    }
}

/// Into the tray of what is chosen and out of it again. The tray says that it
/// takes the card, and shows where it will lie.
#[test]
fn a_card_is_chosen_by_carrying_it_and_taken_back() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(6, 4, 2), size, input);
        let from = table.card(2).center();
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, from, touch);
        let tray = table.seen::<TakenTray>(|_| true)[0].center();
        hand.travels(&mut table.app, tray);
        table.wait(80);
        assert!(table.drag().carries(), "{size} {input:?}");
        assert_eq!(
            table.picked(),
            NONE,
            "a choice changes when it is let go of"
        );
        assert_eq!(table.seen::<TakenGap>(|_| true).len(), 1);
        hand.lets_go(&mut table.app);
        assert_eq!(table.picked(), [2], "{size} {input:?}");
        table.is_at_rest();
        assert_eq!(table.seen::<TakenGap>(|_| true).len(), 0);

        // Let go of within the tray it stays.
        let chosen = table.seen::<TrayTaken>(|card| card.object == id(2))[0];
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, chosen.center(), touch);
        hand.travels(&mut table.app, chosen.center() + Vec2::X * 8.0);
        assert!(table.drag().carries());
        hand.lets_go(&mut table.app);
        assert_eq!(table.picked(), [2]);
        table.is_at_rest();

        // Out of it, it is taken back.
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, chosen.center(), touch);
        hand.travels(&mut table.app, from);
        table.wait(40);
        assert_eq!(table.picked(), [2]);
        hand.lets_go(&mut table.app);
        assert_eq!(table.picked(), NONE, "{size} {input:?}");
        table.is_at_rest();
    }
}

/// A card carried anywhere else than to the chosen ones changes nothing.
#[test]
fn a_card_let_go_of_beside_the_tray_is_not_chosen() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(6, 4, 2), size, input);
        let from = table.card(2).center();
        for to in [table.card(3).center(), Vec2::new(6.0, size.y / 2.0)] {
            let mut hand = table.hand(touch);
            table.takes_hold(&mut hand, from, touch);
            hand.travels(&mut table.app, to);
            table.wait(40);
            hand.lets_go(&mut table.app);
            assert_eq!(table.picked(), NONE, "{size} {input:?} at {to}");
            table.is_at_rest();
        }
    }
}

/// Names in the player's language come while the player is about to carry: the
/// dialog is drawn anew in the very frame of the press, and again while the
/// card is held. It comes along all the same.
#[test]
fn a_card_comes_along_though_the_dialog_is_drawn_anew() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(60, 60, 3), size, input);
        let comes = |table: &mut Table, name: &str| {
            let name = crate::cardtext::fixture::german("Forest", name, None);
            let texts = CardTexts::filed(name);
            table.app.insert_resource(texts);
        };
        let first = table.listed(0);
        let from = table.card(first).center();
        let mut hand = table.hand(touch);
        if !touch {
            hand.goes(&mut table.app, from);
        }
        let before = drawn(&mut table);
        comes(&mut table, "Wald");
        hand.goes_down(&mut table.app, from);
        let once = drawn(&mut table);
        assert_ne!(once, before, "{size} {input:?}: drawn anew");
        table.wait(220);
        table.app.insert_resource(CardTexts::default());
        table.wait(16);
        assert_ne!(drawn(&mut table), once, "{size} {input:?}: and again");
        let tray = table.seen::<TakenTray>(|_| true)[0].center();
        hand.travels(&mut table.app, tray);
        table.wait(80);
        assert!(table.drag().carries(), "{size} {input:?}");
        assert_eq!(table.seen::<TakenGap>(|_| true).len(), 1, "its place");
        hand.lets_go(&mut table.app);
        assert_eq!(table.picked(), [first], "{size} {input:?}");
        table.is_at_rest();
    }
}

/// The same in the frame a card is let go of in: over the tray it is chosen,
/// and one of the chosen that is let go of there stays chosen.
#[test]
fn a_card_is_let_go_of_while_the_dialog_is_drawn_anew() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(60, 60, 3), size, input);
        let first = table.listed(0);
        let tray = table.seen::<TakenTray>(|_| true)[0].center();
        let carry = |table: &mut Table, from: Vec2, to: Vec2, texts: CardTexts| {
            let mut hand = table.hand(touch);
            table.takes_hold(&mut hand, from, touch);
            hand.travels(&mut table.app, to);
            table.wait(60);
            assert!(table.drag().carries(), "{size} {input:?}");
            let before = drawn(table);
            table.app.insert_resource(texts);
            hand.lets_go(&mut table.app);
            assert_ne!(drawn(table), before, "{size} {input:?}: drawn anew");
            table.wait(60);
        };
        let from = table.card(first).center();
        let name = crate::cardtext::fixture::german("Forest", "Wald", None);
        carry(&mut table, from, tray, CardTexts::filed(name));
        assert_eq!(table.picked(), [first], "{size} {input:?}: brought");
        let chosen = table.seen::<TrayTaken>(|card| card.object == id(first))[0].center();
        carry(&mut table, chosen, tray, CardTexts::default());
        assert_eq!(table.picked(), [first], "{size} {input:?}: still there");
        table.is_at_rest();
    }
}

/// What may not be chosen does not come along and says why, and so does one
/// more than the answer may hold.
#[test]
fn a_card_that_may_not_be_chosen_stays_and_says_why() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(6, 4, 2), size, input);
        let carried = |table: &mut Table, n: u32| {
            let from = table.card(n).center();
            let tray = table.seen::<TakenTray>(|_| true)[0].center();
            let mut hand = table.hand(touch);
            table.takes_hold(&mut hand, from, touch);
            hand.travels(&mut table.app, tray);
            let carries = table.drag().carries();
            hand.lets_go(&mut table.app);
            table.is_at_rest();
            carries
        };
        assert!(!carried(&mut table, 6), "{size} {input:?}");
        assert_eq!(table.picked(), NONE);
        assert_eq!(table.says(), Held::NotOffered.sentence());
        assert!(carried(&mut table, 1) && carried(&mut table, 2));
        assert_eq!(table.picked(), [1, 2]);
        assert!(!carried(&mut table, 3), "{size} {input:?}");
        assert_eq!(table.picked(), [1, 2]);
        assert_eq!(table.says(), Held::Full.sentence());
    }
}

/// What was refused lies where it was, and is not drawn as if it were held.
/// The reason is read in the dialog itself on a phone, where it covers the
/// shelf, and goes once it is no longer true.
#[test]
fn a_reason_is_read_and_goes_when_it_is_over() {
    for (size, input, touch) in HANDS {
        let mut table = table(choose(6, 6, 2), size, input);
        for card in [1, 2] {
            let from = table.card(card).center();
            let mut hand = table.hand(touch);
            hand.presses(&mut table.app, from);
            hand.lets_go(&mut table.app);
            table.wait(100);
        }
        assert_eq!(table.picked(), [1, 2], "{size} {input:?}");
        assert_eq!(table.says(), None);
        let from = table.card(3).center();
        let tray = table.seen::<TakenTray>(|_| true)[0];
        let mut hand = table.hand(touch);
        table.takes_hold(&mut hand, from, touch);
        hand.travels(&mut table.app, tray.center());
        table.wait(100);
        assert_eq!(table.says(), Some(Phrase::GuardFull));
        assert_eq!(table.drawn(3), (1.0, 1.0), "{size} {input:?}");
        assert_eq!(table.card(3).center(), from, "{size} {input:?}");
        let tray = table.seen::<TakenTray>(|_| true)[0];
        let read = table.reads(Phrase::GuardFull);
        let here = read.iter().filter(|at| tray.contains(at.center())).count();
        assert_eq!(here, usize::from(size == PHONE), "{read:?} in {tray:?}");
        hand.lets_go(&mut table.app);
        table.is_at_rest();
        assert_eq!(table.says(), Some(Phrase::GuardFull), "it stays to be read");

        let from = table.card(2).center();
        let mut hand = table.hand(touch);
        hand.presses(&mut table.app, from);
        hand.lets_go(&mut table.app);
        table.wait(100);
        assert_eq!(table.picked(), [1]);
        assert_eq!(table.says(), None, "{size} {input:?}: one more may");
        assert_eq!(table.reads(Phrase::GuardFull), []);
    }
}

/// A finger that rests on a card is shown that it comes along from here on,
/// whether the list scrolls or not. A mouse has only pressed it.
#[test]
fn a_card_lifts_under_a_finger_that_rests() {
    for (touch, whole) in [(true, true), (true, false), (false, true)] {
        let duel = if whole { scry(2) } else { choose(60, 60, 3) };
        let input = if touch {
            InputClass::Touch
        } else {
            InputClass::Pointer
        };
        let mut table = table(duel, DESK, input);
        let first = table.listed(0);
        let at = table.card(first).center();
        let mut hand = table.hand(touch);
        hand.presses(&mut table.app, at);
        assert_eq!(table.drawn(first), (1.0, 1.0), "not at once");
        table.wait(220);
        // What is lifted is what will be carried: of a row its picture.
        let (card, picture) = table.drawn(first);
        assert_eq!(picture > 1.02, touch);
        assert_eq!(card > 1.02, touch && whole);
        assert!(!table.drag().carries());
        hand.lets_go(&mut table.app);
        table.wait(50);
        assert_eq!(table.drawn(first), (1.0, 1.0), "it lies again");
    }
}

/// A finger that moves before it rested scrolls the list and carries nothing;
/// a mouse has a wheel for that. A row's grip carries at once.
#[test]
fn a_finger_scrolls_a_long_list() {
    for size in [DESK, PHONE] {
        let mut table = table(choose(60, 60, 3), size, InputClass::Touch);
        let third = table.listed(2);
        let from = table.card(third).center();
        let mut hand = table.hand(true);
        hand.presses(&mut table.app, from);
        hand.travels(&mut table.app, from - Vec2::Y * 60.0);
        assert!(!table.drag().carries());
        let world = table.app.world_mut();
        let mut lists = world.query_filtered::<&ScrollPosition, With<TrayScroll>>();
        let there = lists.single(world).expect("one list").y;
        assert!(there > 40.0, "{size}: {there}");
        hand.lets_go(&mut table.app);
        assert_eq!(
            table.picked(),
            NONE,
            "{size}: the end of a scroll is no tap"
        );
        table.is_at_rest();
    }
}

/// Many cards stand as rows, one pile under the other: a row goes from one to
/// the other as well, by its grip at once.
#[test]
fn a_row_goes_from_pile_to_pile() {
    for (size, input, touch) in HANDS {
        let mut table = table(scry(12), size, input);
        assert_eq!(table.seen::<ArrangeTray>(|_| true), []);
        let heads = table.seen::<drag::PileHead>(|_| true);
        assert_eq!(heads.len(), 2, "{size} {input:?}");
        let (from, third) = (table.card(1), table.card(3));
        let grab = if touch {
            let mut grips = table.seen::<CardGrip>(|_| true);
            grips.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
            grips[0].center()
        } else {
            from.center()
        };
        let mut hand = table.hand(touch);
        hand.presses(&mut table.app, grab);
        hand.travels(
            &mut table.app,
            grab + Vec2::Y * (third.center().y - from.center().y),
        );
        table.wait(80);
        assert_eq!(table.lies(TOP)[..4], [2, 3, 1, 4], "{size} {input:?}");
        // The end of the list: it scrolls on until the other pile is there.
        let list = table.seen::<TrayScroll>(|_| true)[0];
        hand.travels(&mut table.app, Vec2::new(grab.x, list.max.y - 6.0));
        table.wait(4000);
        assert_eq!(table.lies(BOTTOM), [1], "{size} {input:?}");
        hand.lets_go(&mut table.app);
        assert_eq!(table.lies(BOTTOM), [1]);
        table.is_at_rest();
    }
}

/// With motion on, a card let go of glides home from under the pointer: it is
/// seen at its place in no frame before.
#[test]
fn a_card_let_go_of_glides_to_its_place() {
    let mut table = table(scry(3), DESK, InputClass::Pointer);
    let mut prefs = table.app.world_mut().resource_mut::<crate::prefs::Prefs>();
    prefs.edit().reduce_motion = false;
    let from = table.card(1).center();
    let below = table.pile(BOTTOM);
    let to = below.center() + Vec2::new(120.0, 30.0);
    let mut hand = table.hand(false);
    hand.presses(&mut table.app, from);
    hand.travels(&mut table.app, to);
    table.wait(400);
    let held = table.card(1).center();
    assert!(held.distance(to) < 1.0);
    hand.lets_go(&mut table.app);
    let mut last = table.card(1).center();
    assert!(last.distance(held) < 40.0, "{last} from {held}");
    let end = {
        table.wait(1000);
        table.card(1).center()
    };
    assert!(end.distance(held) > 60.0, "it had a way to go");
    // The same way once more, frame by frame.
    let mut hand = table.hand(false);
    hand.presses(&mut table.app, end);
    hand.travels(&mut table.app, to);
    table.wait(400);
    hand.lets_go(&mut table.app);
    last = table.card(1).center();
    for _ in 0..30 {
        table.app.update();
        let now = table.card(1).center();
        assert!(now.distance(end) <= last.distance(end) + 0.5);
        assert!(now.distance(last) < 45.0, "{last} to {now}: a jump");
        last = now;
    }
    assert!(last.distance(end) < 1.0);
}

/// The nodes the listed cards stand on: others after a redraw.
fn drawn(table: &mut Table) -> Vec<Entity> {
    let world = table.app.world_mut();
    let mut cards = world.query_filtered::<Entity, With<TrayCard>>();
    let mut cards: Vec<Entity> = cards.iter(world).collect();
    cards.sort_unstable();
    cards
}

/// Over a hundred cards the dialog is drawn anew only where it shows
/// something else: not by a list a finger scrolls, not by a card on its way
/// to the chosen ones, and for an order once for each place it comes to.
#[test]
fn a_hundred_cards_are_not_drawn_anew_under_a_hand() {
    let mut table = table(choose(100, 100, 3), DESK, InputClass::Touch);
    let before = drawn(&mut table);
    assert_eq!(before.len(), 100, "one node for each card");
    let fourth = table.listed(3);
    let from = table.card(fourth).center();
    let mut finger = table.hand(true);
    finger.presses(&mut table.app, from);
    finger.travels(&mut table.app, from - Vec2::Y * 200.0);
    finger.lets_go(&mut table.app);
    table.wait(60);
    assert_eq!(drawn(&mut table), before, "scrolled");

    let mut table = self::table(choose(100, 100, 3), DESK, InputClass::Pointer);
    let before = drawn(&mut table);
    let third = table.listed(2);
    let from = table.card(third).center();
    let tray = table.seen::<TakenTray>(|_| true)[0].center();
    let mut mouse = table.hand(false);
    mouse.presses(&mut table.app, from);
    mouse.travels(&mut table.app, tray);
    table.wait(200);
    assert!(table.drag().carries());
    assert_eq!(drawn(&mut table), before, "carried over the tray");
    mouse.lets_go(&mut table.app);
    assert_eq!(table.picked(), [third]);

    let mut table = self::table(scry(100), DESK, InputClass::Pointer);
    let (first, third) = (table.card(1).center(), table.card(3).center());
    let mut mouse = table.hand(false);
    mouse.presses(&mut table.app, first);
    mouse.goes(&mut table.app, first + Vec2::Y * 7.0);
    table.wait(100);
    let mut redraws = 0;
    let mut last = drawn(&mut table);
    for step in 1..=60_u8 {
        let way = f32::from(step) / 60.0;
        mouse.goes(&mut table.app, first.lerp(third, way));
        let now = drawn(&mut table);
        redraws += usize::from(now != last);
        last = now;
    }
    assert_eq!(table.lies(TOP)[..4], [2, 3, 1, 4]);
    assert_eq!(redraws, 2, "two places on the way");
}
