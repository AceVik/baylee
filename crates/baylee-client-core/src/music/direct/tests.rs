use super::*;
use crate::test_support::{ViewBuilder, token};
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_view::AttackerView;

fn quiet() -> PlayerView {
    ViewBuilder::new(2).build()
}

/// What the table reads as, with what `memory` saw before it.
fn at_table(view: &PlayerView, memory: &mut Memory) -> Reading {
    witness(view, memory)
}

fn attack(view: &mut PlayerView, creatures: u32) {
    view.combat.attackers = (0..creatures)
        .map(|slot| AttackerView {
            creature: ObjectId::new(100 + slot, 0),
            defending: Defender::Player(PlayerId::new(1)),
            blocked: false,
        })
        .collect();
}

/// The request survives its word: every scene, with the stinger's counter
/// and kind on bits of their own, and the counter wraps at eight.
#[test]
fn a_request_packs_into_one_word() {
    for scene in 0..=22 {
        let scene = Scene::of(scene);
        for stingers in 0..8 {
            for stinger_epic in [false, true] {
                for opening in 0..8 {
                    let request = ScoreRequest {
                        scene,
                        stingers,
                        stinger_epic,
                        opening,
                    };
                    assert_eq!(ScoreRequest::unpack(request.pack()), request);
                }
            }
        }
    }
    let counted = |stingers| {
        ScoreRequest {
            stingers,
            ..ScoreRequest::default()
        }
        .pack()
    };
    assert_eq!(counted(9), counted(1));
}

/// The screens: the front door, the lobby and the builder each their scene;
/// a result is its ending, whatever the phase says.
#[test]
fn every_place_has_its_scene() {
    let mut memory = Memory::default();
    for (place, scene) in [
        (Place::FrontDoor, Scene::FrontDoor),
        (Place::Lobby, Scene::Lobby),
        (Place::Build, Scene::Build),
        (Place::Tower, Scene::Tower),
        (Place::Adventure, Scene::Adventure),
        (Place::Whisperwood, Scene::Whisperwood),
        (Place::EchoVault, Scene::EchoVault),
        (Place::Meadow, Scene::Meadow),
        (Place::Fen, Scene::Fen),
        (Place::Ridge, Scene::Ridge),
        (Place::Capital, Scene::Capital),
        (Place::Harbor, Scene::Harbor),
        (Place::Frost, Scene::Frost),
        (Place::Gorge, Scene::Gorge),
        (Place::Bloom, Scene::Bloom),
        (Place::Summit, Scene::Summit),
        (Place::Opening, Scene::Opening),
    ] {
        let request = direct(place, None, None, &mut memory, 0.016);
        assert_eq!(request.scene, scene);
        assert_eq!(ScoreRequest::unpack(request.pack()), request, "{scene:?}");
    }
    let view = quiet();
    let table = direct(Place::Table, Some(&view), None, &mut memory, 0.016);
    assert_eq!(table.scene, Scene::Table);
    for (ending, scene) in [
        (Ending::of(Some(true)), Scene::Victory),
        (Ending::of(None), Scene::Draw),
        (Ending::of(Some(false)), Scene::Defeat),
    ] {
        let request = direct(
            Place::Finished,
            Some(&view),
            Some(ending),
            &mut memory,
            0.016,
        );
        assert_eq!(request.scene, scene);
    }
}

/// A quiet board is calm, and its tension is nearly nothing; it is this
/// seat's turn, or another's, by the view's active seat.
#[test]
fn a_quiet_board_is_calm() {
    let mut view = quiet();
    let request = at_table(&view, &mut Memory::default());
    assert!(request.tension < 0.1, "{}", request.tension);
    assert!(request.own_turn && !request.combat && !request.lethal);
    view.active = PlayerId::new(1);
    assert!(!at_table(&view, &mut Memory::default()).own_turn);
}

/// Each signal of design §3.1 adds what it says: combat a quarter (and a
/// twentieth for each attacker beyond two), a big spell a fifth, low life
/// three tenths (four for this seat's own), a player about to lose a fifth;
/// a lethal board is a flag, not a number.
#[test]
fn every_signal_adds_its_tension() {
    let base = at_table(&quiet(), &mut Memory::default()).tension;
    let tension = |view: &PlayerView| at_table(view, &mut Memory::default()).tension - base;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;

    let mut view = quiet();
    attack(&mut view, 1);
    assert!(near(tension(&view), 0.25));
    attack(&mut view, 4);
    assert!(near(tension(&view), 0.35), "two attackers beyond two");

    let mut big = token(5, 1, "Fireball", 0, 0);
    big.mana_value = 6;
    let view = ViewBuilder::new(2).with_stack(vec![big]).build();
    let request = at_table(&view, &mut Memory::default());
    assert!(request.big_spell && near(tension(&view), 0.2));

    let mut view = quiet();
    view.seats[1].life = 4;
    assert!(near(tension(&view), 0.3), "an opponent's low life");
    view.seats[0].life = 5;
    assert!(near(tension(&view), 0.4), "this seat's own");
    let mut view = quiet();
    view.seats[1].poison = 8;
    assert!(at_table(&view, &mut Memory::default()).low_life);

    let mut view = quiet();
    view.seats[1].library_count = 2;
    let request = at_table(&view, &mut Memory::default());
    assert!(request.about_to_lose && near(tension(&view), 0.2));

    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![token(9, 0, "Giant", 12, 12)])
        .build();
    view.seats[1].life = 12;
    let request = at_table(&view, &mut Memory::default());
    assert!(request.lethal, "twelve power against twelve life");
    view.battlefield[0].summoning_sick = true;
    assert!(
        !at_table(&view, &mut Memory::default()).lethal,
        "a creature just arrived attacks no one"
    );
    view.battlefield[0].summoning_sick = false;
    view.battlefield[0].status = baylee_view::ObjectStatus::TAPPED;
    assert!(
        !at_table(&view, &mut Memory::default()).lethal,
        "nor does a tapped one"
    );
}

/// Activity is a burst on a new snapshot only, decaying over seconds; a
/// repeated snapshot is not counted twice; leaving the table forgets it.
#[test]
fn activity_decays_and_a_repeated_snapshot_is_not_counted() {
    let mut memory = Memory::default();
    let mut view = quiet();
    let calm = at_table(&view, &mut memory).tension;
    view.seq += 1;
    view.seats[0].life -= 7;
    let peak = at_table(&view, &mut memory).tension;
    let again = at_table(&view, &mut memory).tension;
    direct(Place::Table, Some(&view), None, &mut memory, 9.0);
    let later = at_table(&view, &mut memory).tension;
    assert!(peak > calm + 0.2, "{calm} → {peak}");
    assert!(
        (again - peak).abs() < 1e-6,
        "the same snapshot again adds nothing"
    );
    assert!(later < peak && later > calm, "decays: {later}");
    direct(Place::Lobby, None, None, &mut memory, 0.1);
    assert!(memory.activity.abs() < f32::EPSILON && memory.seq.is_none());
}

#[test]
fn stack_depth_scales_intensity_from_calm_to_epic_and_settles_on_resolution() {
    let mut memory = Memory::default();
    let mut view = quiet();
    let r0 = at_table(&view, &mut memory);
    assert_eq!(r0.stack_depth, 0);
    assert!(
        r0.epicness() < 0.15,
        "empty stack is calm: {}",
        r0.epicness()
    );

    let mut last_epic = r0.epicness();
    for depth in 1..=5_u32 {
        view.seq += 1;
        view.stack = (0..depth)
            .map(|i| {
                let mut spell = token(50 + i, 0, "Bolt", 0, 0);
                spell.mana_value = 2;
                spell
            })
            .collect();
        let req = at_table(&view, &mut memory);
        assert_eq!(req.stack_depth, depth as usize);
        if depth <= 4 {
            assert!(
                req.epicness() > last_epic,
                "depth {depth}: {} <= {last_epic}",
                req.epicness()
            );
        }
        last_epic = req.epicness();
    }
    assert!(
        last_epic > 0.90,
        "deep stack reaches epic climax: {last_epic}"
    );

    // Stack resolves back to empty: stack_depth clears immediately and flurry decays smoothly.
    view.seq += 1;
    view.stack.clear();
    let after_resolve = at_table(&view, &mut memory);
    assert_eq!(after_resolve.stack_depth, 0);
    assert!(after_resolve.epicness() < last_epic);
    direct(Place::Table, Some(&view), None, &mut memory, 12.0);
    let settled = at_table(&view, &mut memory);
    assert!(
        settled.epicness() < 0.12,
        "settled back to calm: {}",
        settled.epicness()
    );
}

/// Plays `seconds` of one view at the table in half-second frames, and
/// returns how many stingers were asked for and the last request.
fn hold(view: &mut PlayerView, memory: &mut Memory, seconds: f32) -> (usize, ScoreRequest) {
    view.seq += 1;
    let mut fired = 0;
    let mut before = memory.stingers;
    let mut last = ScoreRequest::default();
    let mut elapsed = 0.0;
    while elapsed < seconds {
        last = direct(Place::Table, Some(view), None, memory, 0.5);
        if last.stingers != before {
            fired += 1;
            before = last.stingers;
        }
        elapsed += 0.5;
    }
    (fired, last)
}

fn lethal_board() -> PlayerView {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![token(9, 0, "Giant", 12, 12)])
        .build();
    view.seats[1].life = 12;
    view
}

/// A quiet game asks for no stinger however long it lasts.
#[test]
fn a_quiet_game_has_no_stinger() {
    let mut memory = Memory::default();
    assert_eq!(hold(&mut quiet(), &mut memory, 600.0).0, 0);
}

/// One lethal swing after the grace asks for exactly one stinger, the epic
/// one, although the lethal board, the attack and the epicness each rise.
#[test]
fn a_lethal_swing_fires_one_epic_stinger() {
    let mut memory = Memory::default();
    let (fired, _) = hold(&mut quiet(), &mut memory, 30.0);
    assert_eq!(fired, 0);
    let mut view = lethal_board();
    let (fired, last) = hold(&mut view, &mut memory, 5.0);
    assert_eq!(fired, 1, "the board reads lethal");
    assert!(last.stinger_epic);
    attack(&mut view, 1);
    view.seats[1].life = 4;
    let (fired, _) = hold(&mut view, &mut memory, 10.0);
    assert_eq!(fired, 0, "the swing itself is inside the cooldown");
}

fn charge() -> PlayerView {
    let mut view = quiet();
    view.seats[1].life = 4;
    attack(&mut view, 1);
    view
}

fn doomed() -> PlayerView {
    let mut view = quiet();
    view.seats[1].library_count = 2;
    view
}

/// The cooldown holds a second peak back; after it, the next rising edge
/// plays. An edge inside the cooldown is dropped, not kept for later, and
/// an epic cause that has played does not play again in the same game.
#[test]
fn the_cooldown_holds() {
    let mut memory = Memory::default();
    hold(&mut quiet(), &mut memory, 30.0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, 2.0);
    assert_eq!(fired, 1);
    hold(&mut quiet(), &mut memory, 10.0);
    let (fired, _) = hold(&mut charge(), &mut memory, 2.0);
    assert_eq!(fired, 0, "12 s after the first");
    let (fired, _) = hold(&mut charge(), &mut memory, 60.0);
    assert_eq!(fired, 0, "a peak that stays is no new edge");
    hold(&mut quiet(), &mut memory, 1.0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, 2.0);
    assert_eq!(fired, 0, "lethal has had its stinger this game");
    hold(&mut quiet(), &mut memory, 1.0);
    let (fired, last) = hold(&mut doomed(), &mut memory, 2.0);
    assert_eq!(fired, 1, "past the cooldown, a new epic cause plays");
    assert!(last.stinger_epic);
    hold(&mut quiet(), &mut memory, 1.0);
    let (fired, _) = hold(&mut charge(), &mut memory, 2.0);
    assert_eq!(fired, 0, "inside the new cooldown");
    const { assert!(STINGER_COOLDOWN >= 45.0) };
}

/// A stalled board that reads lethal on one player's turn and not on the
/// other's, for ten minutes, plays the epic stinger once; the next game
/// may play it again.
#[test]
fn a_standoff_plays_its_stinger_once() {
    let mut memory = Memory::default();
    hold(&mut quiet(), &mut memory, 30.0);
    let mut view = lethal_board();
    let mut fired = 0;
    for turn in 0..20 {
        view.active = PlayerId::new(turn % 2);
        fired += hold(&mut view, &mut memory, 30.0).0;
    }
    assert_eq!(fired, 1);
    direct(Place::Lobby, None, None, &mut memory, 0.5);
    direct(Place::Opening, None, None, &mut memory, 0.5);
    hold(&mut quiet(), &mut memory, 30.0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, 2.0);
    assert_eq!(fired, 1, "a new game");
}

/// Nothing in a game's first twenty seconds, and the edge is not saved up.
#[test]
fn no_stinger_in_the_first_twenty_seconds() {
    let mut memory = Memory::default();
    direct(Place::Opening, None, None, &mut memory, 0.5);
    let (fired, _) = hold(&mut quiet(), &mut memory, 5.0);
    assert_eq!(fired, 0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, 40.0);
    assert_eq!(fired, 0, "lethal from second five: inside the grace");
    const { assert!(STINGER_GRACE >= 20.0) };
}

/// A lesser peak, this seat's own attack on a player at low life, asks for
/// the call; the stinger counter survives a return to the lobby.
#[test]
fn a_decisive_attack_fires_the_call() {
    let mut memory = Memory::default();
    let mut view = quiet();
    view.seats[1].life = 4;
    let (fired, _) = hold(&mut view, &mut memory, 30.0);
    assert_eq!(fired, 0, "low life alone is no peak");
    attack(&mut view, 1);
    let (fired, last) = hold(&mut view, &mut memory, 3.0);
    assert_eq!(fired, 1);
    assert!(!last.stinger_epic, "the call, not the epic");
    let lobby = direct(Place::Lobby, None, None, &mut memory, 0.5);
    assert_eq!(lobby.stingers, last.stingers, "kept, so nothing replays");
}

/// Only the lobby and deck building change with the season; a game, the
/// Tower and the sign-in sound as they do all the year.
#[test]
fn the_season_changes_the_lobby_alone() {
    for scene in (0..=22).map(Scene::of) {
        assert_eq!(scene.in_season(Look::Plain), scene);
        let there = matches!(scene, Scene::Lobby | Scene::Build);
        for (look, wanted) in [
            (Look::Christmas, Scene::LobbyChristmas),
            (Look::NewYear, Scene::LobbyNewYear),
        ] {
            let expected = if there { wanted } else { scene };
            assert_eq!(scene.in_season(look), expected, "{scene:?}");
        }
    }
}
