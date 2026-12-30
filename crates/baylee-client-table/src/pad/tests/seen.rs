//! What a player with a controller in hand sees beside the table's own: the
//! picture of the card the focus rests on, and the menu round the stick.

use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::test_support::statics;
use baylee_engine::choice::{LegalActions, Pending};
use bevy::ui::{ComputedNode, UiGlobalTransform};

use super::super::overlay::menu::{GROUND, HUB, Part, stands};
use super::PadButton::{Down, East, Left, Menu, Right, South, StickRight, TriggerLeft as MENU, Up};
use super::answers::board;
use super::whole::whole_in;
use super::*;
use crate::pad::glance::Looked;
use crate::pad::wheel::Wheel;

const DESK: UVec2 = UVec2::new(1600, 1000);
const PHONE: UVec2 = UVec2::new(844, 390);

fn priority() -> Pending {
    Pending::Priority {
        player: baylee_core::ids::PlayerId::new(0),
        legal: Box::new(LegalActions {
            can_pass: true,
            ..default()
        }),
    }
}

fn discard() -> Pending {
    Pending::DiscardChoice {
        player: baylee_core::ids::PlayerId::new(0),
        count: 1,
    }
}

/// A turn of one's own, with the controller in hand and nothing touched yet.
fn playing(size: UVec2) -> Bench {
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(board().build());
    let mut bench = whole_in(duel, size);
    bench.plays(&[East]);
    bench.asks(priority());
    bench
}

fn pictured(bench: &mut Bench) -> bool {
    let looks = bench.app.world().resource::<Looked>().0.is_some();
    let drawn = bench.says(Phrase::PictureKeeps) || bench.says(Phrase::PicturePutsAway);
    assert_eq!(looks, drawn, "what is asked for is what is drawn");
    drawn
}

#[test]
fn a_picture_comes_to_rest_and_goes() {
    for size in [DESK, PHONE] {
        let mut bench = playing(size);
        assert!(!pictured(&mut bench), "nobody has asked for one");
        bench.press(Right);
        bench.wait(4);
        assert!(!pictured(&mut bench), "the cursor may still be on its way");
        bench.wait(6);
        assert!(pictured(&mut bench));
        // By itself after a few seconds, and it does not come back.
        bench.wait(130);
        assert!(!pictured(&mut bench));
        bench.wait(130);
        assert!(!pictured(&mut bench));
        // A deed, and a question that comes.
        bench.plays(&[Right]);
        assert!(pictured(&mut bench));
        bench.press(South);
        assert!(!pictured(&mut bench));
        bench.plays(&[Right]);
        assert!(pictured(&mut bench));
        bench.asks(discard());
        assert!(!pictured(&mut bench));
        // Somebody else's action.
        bench.plays(&[Right]);
        assert!(pictured(&mut bench));
        let mut duel = bench.app.world_mut().resource_mut::<Duel>();
        let mut view = duel.view.clone().expect("a view");
        view.seq += 1;
        duel.receive_view(view);
        bench.wait(2);
        assert!(!pictured(&mut bench));
    }
}

#[test]
fn a_picture_is_held_open_by_one_button_and_back_puts_only_it_away() {
    let mut bench = playing(DESK);
    bench.plays(&[Right, StickRight]);
    bench.wait(200);
    assert!(bench.says(Phrase::PicturePutsAway));
    bench.asks(discard());
    assert!(bench.says(Phrase::PicturePutsAway), "read at leisure");
    let asked = bench.press(East);
    assert!(asked.is_empty(), "{asked:?}");
    bench.wait(1);
    assert!(!pictured(&mut bench));
    assert_eq!(bench.press(East), [Action::Cancel]);
    // The button again, and with nothing up it brings the picture at once.
    bench.press(Right);
    bench.press(StickRight);
    bench.wait(1);
    assert!(bench.says(Phrase::PicturePutsAway));
    bench.press(StickRight);
    bench.wait(1);
    assert!(!pictured(&mut bench));
    assert!(bench.sent().is_empty());
}

/// The cursor stands on a card and no picture is up: Back shuts the menu that is
/// seen, with one press.
#[test]
fn back_is_not_spent_on_a_picture_that_is_not_there() {
    let mut bench = playing(DESK);
    bench.plays(&[Right]);
    bench.wait(130);
    assert!(!pictured(&mut bench), "it has gone by itself");
    // In front of a question, and between two of them.
    for asked in [true, false] {
        if !asked {
            bench.app.world_mut().resource_mut::<Duel>().interaction = None;
        }
        bench.plays(&[Menu]);
        bench.wait(10);
        assert!(bench.app.world().resource::<Duel>().game_menu, "{asked}");
        bench.plays(&[East]);
        let duel = bench.app.world().resource::<Duel>();
        assert!(!duel.game_menu, "one press shuts it: {asked}");
        assert!(duel.hovered.is_some(), "the cursor stands where it stood");
    }
}

/// With a mouse the picture is the pointer's, as it always was.
#[test]
fn a_mouse_needs_no_rest() {
    let mut bench = playing(DESK);
    bench.plays(&[Right]);
    bench.wait(130);
    let card = bench.app.world().resource::<Duel>().hovered;
    assert!(card.is_some(), "the cursor still stands there");
    *bench.app.world_mut().resource_mut::<Hands>() = Hands::Mouse;
    bench.wait(2);
    let world = bench.app.world_mut();
    let drawn = world
        .query::<&crate::hud::PreviewResize>()
        .iter(world)
        .count();
    assert!(drawn > 0);
}

/// Every word of the menu stands in its own slice, and what the chosen deed
/// does in the middle, in every language and at both sizes.
#[test]
fn the_menu_has_room_for_its_words() {
    let ways: [&[PadButton]; 8] = [
        &[Up],
        &[Up, Right],
        &[Right],
        &[Down, Right],
        &[Down],
        &[Down, Left],
        &[Left],
        &[Up, Left],
    ];
    let mut bad = Vec::new();
    for size in [DESK, PHONE] {
        let mut bench = playing(size);
        #[allow(clippy::cast_precision_loss)] // a window
        let ui = bench
            .app
            .world()
            .get_resource::<UiScale>()
            .map_or(1.0, |ui| ui.0);
        let (by, foot) = stands(size.y as f32, ui);
        let middle = (size.as_vec2() - Vec2::Y * foot) / 2.0;
        assert_eq!(foot > 0.0, size == DESK, "clear of the answers at a desk");
        for lang in Lang::ALL {
            bench
                .app
                .world_mut()
                .resource_mut::<crate::settings::ClientSettings>()
                .lang = lang.code().to_string();
            bench.set(MENU, true);
            bench.wait(8);
            for (at, way) in ways.into_iter().enumerate() {
                for button in way {
                    bench.set(*button, true);
                }
                bench.wait(3);
                assert_eq!(bench.app.world().resource::<Wheel>().at, Some(at));
                let told = format!("{size} {lang:?} {at}");
                fits(&mut bench, middle, by, &told, &mut bad);
                for button in way {
                    bench.set(*button, false);
                }
                bench.wait(1);
            }
            bench.set(MENU, false);
            bench.wait(2);
        }
        let sent = bench.sent();
        assert!(sent.is_empty(), "{sent:?}");
    }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// What does not stand where it belongs is told, all of it.
fn fits(bench: &mut Bench, middle: Vec2, by: f32, told: &str, bad: &mut Vec<String>) {
    let world = bench.app.world_mut();
    let mut within = world.query::<&Children>();
    let mut words = world.query::<(&Text, &ComputedNode, &UiGlobalTransform)>();
    let mut parts = world.query::<(Entity, &Part)>();
    let (within, words) = (within.query(world), words.query(world));
    let mut seen = 0;
    for (entity, Part(slice)) in parts.query(world).iter() {
        for at in within.iter_descendants(entity) {
            let Ok((text, node, place)) = words.get(at) else {
                continue;
            };
            seen += 1;
            let half = node.size() / 2.0;
            for corner in [
                half,
                -half,
                half * Vec2::new(1.0, -1.0),
                half * Vec2::new(-1.0, 1.0),
            ] {
                let out = place.translation + corner - middle;
                let far = out.length();
                let told = format!("{told}: {:?} at {out}, {far}", text.0);
                let Some(slice) = *slice else {
                    if far > HUB / 2.0 * by {
                        bad.push(format!("out of the middle, {told}"));
                    }
                    continue;
                };
                if far < HUB / 2.0 * by || far > GROUND / 2.0 * by {
                    bad.push(format!("out of the ring, {told}"));
                }
                // How far past the lines beside it, to either side.
                #[allow(clippy::cast_precision_loss)] // one of eight
                let straight = slice as f32 * std::f32::consts::FRAC_PI_4;
                let aside = (out.x.atan2(-out.y) - straight + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                let over = (aside.abs() - std::f32::consts::FRAC_PI_8) * far;
                if over > 1.0 {
                    bad.push(format!("{over} into the next slice, {told}"));
                }
            }
        }
    }
    assert!(seen >= 8 * 2 + 3, "{told}: {seen}");
}
