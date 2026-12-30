//! The dialog in every language: no line of it is cut and none leaves the
//! button or the band it stands in, on a desk and on a phone.
//!
//! Lines that are shortened with an ellipsis where they have no room are left
//! out: a card's name, a pile's, the question in the head.

use super::table::{DESK, PHONE, Table, choose, id, scry, table};
use super::*;
use crate::hud::tray::bar::WaitingBar;
use crate::shellkit::InputClass;
use crate::zonehelp::{Offered, ZoneHelp};
use baylee_client_core::browser::helper::Door;
use baylee_client_core::guard::Held;
use baylee_client_kit::elide::ElideText;
use bevy::text::TextLayoutInfo;
use bevy::ui::UiGlobalTransform;

/// A line that is cut or stands over the edge of what holds it.
#[derive(Debug)]
#[allow(dead_code)] // what a failure prints
struct Cut {
    words: String,
    line: Rect,
    inside: Rect,
}

/// Every line of the dialog and of its bar that does not fit, and how many
/// there are.
fn cut(table: &mut Table) -> (Vec<Cut>, usize) {
    let world = table.app.world_mut();
    let mut lines = world.query_filtered::<(
        Entity,
        &Text,
        &TextLayoutInfo,
        &ComputedNode,
        &UiGlobalTransform,
    ), Without<ElideText>>();
    let lines: Vec<_> = lines
        .iter(world)
        .map(|(entity, text, laid, node, at)| {
            let size = node.size().max(laid.size);
            (
                entity,
                text.0.clone(),
                Rect::from_center_size(at.translation, size),
            )
        })
        .collect();
    let (mut found, mut read) = (Vec::new(), 0);
    for (entity, words, line) in lines {
        let mut boxes: Vec<Rect> = Vec::new();
        let mut next = world.get::<ChildOf>(entity).map(ChildOf::parent);
        let (mut ours, mut scrolls) = (false, false);
        while let Some(at) = next {
            ours |= world.get::<TrayPanel>(at).is_some() || world.get::<WaitingBar>(at).is_some();
            let (Some(node), Some(place)) = (
                world.get::<ComputedNode>(at),
                world.get::<UiGlobalTransform>(at),
            ) else {
                break;
            };
            let rect = Rect::from_center_size(place.translation, node.size());
            let clips = world
                .get::<Node>(at)
                .is_some_and(|node| node.overflow.x == OverflowAxis::Clip);
            if clips || world.get::<UiButton>(at).is_some() {
                boxes.push(rect);
            }
            scrolls |= world
                .get::<Node>(at)
                .is_some_and(|node| node.overflow.y == OverflowAxis::Scroll);
            if ours {
                // What does not scroll is in sight from top to bottom.
                let out = line.min.y < rect.min.y - 1.0 || line.max.y > rect.max.y + 1.0;
                if out && !scrolls {
                    found.push(Cut {
                        words: words.clone(),
                        line,
                        inside: rect,
                    });
                }
                break;
            }
            next = world.get::<ChildOf>(at).map(ChildOf::parent);
        }
        if !ours || words.trim().is_empty() {
            continue;
        }
        read += 1;
        let over =
            |inside: &&Rect| line.min.x < inside.min.x - 1.0 || line.max.x > inside.max.x + 1.0;
        if let Some(inside) = boxes.iter().find(over) {
            found.push(Cut {
                words,
                line,
                inside: *inside,
            });
        }
    }
    (found, read)
}

/// What the dialog is looked at for: an order of a few cards and of many, a
/// choice with one of them taken, a long list with the statistics beside it,
/// one with the assistant beside it, "none of them" asked back, each reason
/// for a card to stay, and the bar.
fn scenes() -> Vec<(&'static str, crate::Duel)> {
    let mut taken = choose(6, 4, 2);
    taken
        .interaction
        .as_mut()
        .expect("a question")
        .toggle(id(2));
    let mut counted = choose(60, 40, 3);
    counted.own_deck = (0..60)
        .filter_map(|_| baylee_cards::decks::by_name("Forest"))
        .collect();
    counted.browser.toggle_figures();
    let mut helped = choose(60, 40, 3);
    helped.browser.toggle_helper(Door::Cards);
    let mut sure = choose(6, 4, 2);
    assert!(!sure.means_none(), "it asks back");
    let mut full = choose(6, 4, 2);
    for card in [1, 2] {
        full.interaction.as_mut().expect("asked").toggle(id(card));
    }
    full.say_held(Held::Full);
    let [first, other] = [Held::AnswerFirst, Held::NotOffered].map(|held| {
        let mut sure = choose(6, 4, 2);
        assert!(!sure.means_none(), "it asks back");
        sure.say_held(held);
        sure
    });
    let mut aside = choose(6, 4, 2);
    aside.put_the_sheet_down();
    vec![
        ("a few to order", scry(3)),
        ("many to order", scry(12)),
        ("one taken", taken),
        ("the statistics", counted),
        ("the assistant", helped),
        ("none of them", sure),
        ("no more than two", full),
        ("answer first", first),
        ("not offered", other),
        ("the bar", aside),
    ]
}

fn every_language_fits(size: Vec2, input: InputClass) {
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        let mut table = table(scry(3), size, input);
        crate::face::testing::speak(&mut table.app, lang);
        table
            .app
            .insert_resource(ZoneHelp::offering(Offered {
                off: None,
                cards: true,
                ..Offered::default()
            }))
            .add_systems(
                Update,
                crate::hud::sync_the_bar.after(crate::hud::sync_overlay),
            );
        let world = table.app.world_mut();
        world.resource_mut::<crate::settings::ClientSettings>().lang = lang.code().into();
        for (scene, duel) in scenes() {
            table.app.insert_resource(duel);
            table.wait(60);
            let (cut, read) = cut(&mut table);
            assert!(read > 2, "{lang:?}, {scene}: only {read} lines stand");
            for cut in cut {
                wrong.push(format!("{lang:?}, {scene}: {cut:?}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} lines:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn every_language_fits_on_a_desk() {
    every_language_fits(DESK, InputClass::Pointer);
}

#[test]
fn every_language_fits_a_finger_on_a_desk() {
    every_language_fits(DESK, InputClass::Touch);
}

#[test]
fn every_language_fits_on_a_phone() {
    every_language_fits(PHONE, InputClass::Touch);
}
