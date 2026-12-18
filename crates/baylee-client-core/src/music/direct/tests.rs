use super::*;
use crate::test_support::{ViewBuilder, token};
use baylee_core::ids::{Defender, ObjectId};
use baylee_view::AttackerView;

fn quiet() -> PlayerView {
    ViewBuilder::new(2).build()
}

fn at_table(view: &PlayerView, memory: &mut Memory) -> ScoreRequest {
    direct(
        Place::Table,
        Some(view),
        None,
        MusicTheme::Thorn,
        memory,
        0.016,
    )
}

/// The chosen theme rides in the request; "rotating" starts where the seed
/// says and moves on at every table that opens.
#[test]
fn the_theme_is_chosen_and_rotates_by_table() {
    let mut memory = Memory::default();
    for (choice, theme) in [
        (MusicTheme::Ember, Theme::Ember),
        (MusicTheme::Glass, Theme::Glass),
        (MusicTheme::Thorn, Theme::Thorn),
        (MusicTheme::Tide, Theme::Tide),
        (MusicTheme::Star, Theme::Star),
    ] {
        let request = direct(Place::Lobby, None, None, choice, &mut memory, 0.016);
        assert_eq!(request.theme, theme);
        assert_eq!(ScoreRequest::unpack(request.pack()).theme, theme);
    }
    let rotating = MusicTheme::Rotating;
    let mut memory = Memory::seeded(1);
    let first = direct(Place::Lobby, None, None, rotating, &mut memory, 0.016).theme;
    assert_eq!(first, Theme::Glass, "the seed picks the first");
    direct(Place::Opening, None, None, rotating, &mut memory, 0.016);
    let view = quiet();
    let second = direct(
        Place::Table,
        Some(&view),
        None,
        rotating,
        &mut memory,
        0.016,
    )
    .theme;
    assert_eq!(second, Theme::Thorn, "the next table, the next theme");
    let back = direct(Place::Lobby, None, None, rotating, &mut memory, 0.016).theme;
    assert_eq!(
        back, second,
        "it keeps its theme back in the lobby until the next table"
    );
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

/// The request survives its word: every field, and a tension that is no
/// number is none.
#[test]
fn a_request_packs_into_one_word() {
    let request = ScoreRequest {
        scene: Scene::Defeat,
        tension: 0.637,
        combat: true,
        big_spell: false,
        low_life: true,
        lethal: false,
        own_turn: true,
        about_to_lose: true,
        hunt_mine: true,
        hunts: 13,
        monarchs: 2,
        spells: 15,
        arrivals: 7,
        turn_seat: 5,
        theme: Theme::Tide,
        samples: SampleSet::Original441,
        stack_depth: 5,
        blockers: true,
        action_intensity: 0.842,
        recorded: true,
        stingers: 6,
        stinger_epic: true,
    };
    assert_eq!(ScoreRequest::unpack(request.pack()), request);
    // The new fields and the higher scenes stand on their own bits: each one
    // alone round-trips and leaves every other field at its default.
    for alone in [
        ScoreRequest {
            scene: Scene::Tower,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            scene: Scene::Adventure,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            scene: Scene::Whisperwood,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            scene: Scene::EchoVault,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            recorded: true,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            stingers: 7,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            stinger_epic: true,
            ..ScoreRequest::default()
        },
        ScoreRequest {
            theme: Theme::Iron,
            action_intensity: 1.0,
            ..ScoreRequest::default()
        },
    ] {
        assert_eq!(ScoreRequest::unpack(alone.pack()), alone, "{alone:?}");
    }
    // Every field at its widest still fits the word.
    let full = ScoreRequest {
        scene: Scene::EchoVault,
        tension: 1.0,
        hunts: 15,
        monarchs: 15,
        spells: 15,
        arrivals: 15,
        turn_seat: 7,
        theme: Theme::Iron,
        stack_depth: 7,
        action_intensity: 1.0,
        stingers: 7,
        ..request
    };
    assert_eq!(ScoreRequest::unpack(full.pack()), full);
    assert_eq!(
        ScoreRequest {
            stingers: 9,
            ..ScoreRequest::default()
        }
        .pack(),
        ScoreRequest {
            stingers: 1,
            ..ScoreRequest::default()
        }
        .pack(),
        "the stinger counter wraps at eight"
    );
}

#[test]
fn packed_score_clamps_invalid_readings() {
    let nan = ScoreRequest {
        tension: f32::NAN,
        action_intensity: f32::NAN,
        ..ScoreRequest::default()
    };
    let unpacked_nan = ScoreRequest::unpack(nan.pack());
    assert!(unpacked_nan.tension.abs() < f32::EPSILON);
    assert!(unpacked_nan.action_intensity.abs() < f32::EPSILON);
    let loud = ScoreRequest {
        tension: 3.0,
        stack_depth: 42,
        action_intensity: 2.5,
        ..ScoreRequest::default()
    };
    let unpacked_loud = ScoreRequest::unpack(loud.pack());
    assert!((unpacked_loud.tension - 1.0).abs() < f32::EPSILON);
    assert_eq!(unpacked_loud.stack_depth, 7);
    assert!((unpacked_loud.action_intensity - 1.0).abs() < f32::EPSILON);
}

/// The screens: the front door, the lobby and the builder each their scene;
/// a table opening counts one arrival; a result is its ending, whatever the
/// phase says.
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
        let request = direct(place, None, None, MusicTheme::Thorn, &mut memory, 0.016);
        assert_eq!(request.scene, scene);
        assert_eq!(ScoreRequest::unpack(request.pack()), request, "{scene:?}");
    }
    assert_eq!(memory.arrivals, 1, "one table opened");
    direct(
        Place::Opening,
        None,
        None,
        MusicTheme::Thorn,
        &mut memory,
        0.016,
    );
    assert_eq!(
        memory.arrivals, 1,
        "an opening is one arrival however long it takes"
    );
    let view = quiet();
    assert_eq!(at_table(&view, &mut memory).scene, Scene::Table);
    for (ending, scene) in [
        (Ending::of(Some(true)), Scene::Victory),
        (Ending::of(None), Scene::Draw),
        (Ending::of(Some(false)), Scene::Defeat),
    ] {
        let request = direct(
            Place::Finished,
            Some(&view),
            Some(ending),
            MusicTheme::Thorn,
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
    let request = at_table(&view, &mut Memory::default());
    assert!(!request.own_turn);
    assert_eq!(request.turn_seat, 1);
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

/// The horn is asked for on the edge of an attack, once a turn at most,
/// and remembers whose attack it was; the monarch changing hands and a big
/// spell arriving are accents counted once each.
#[test]
fn accents_are_counted_once() {
    let mut memory = Memory::default();
    let mut view = quiet();
    at_table(&view, &mut memory);
    view.seq += 1;
    attack(&mut view, 2);
    let request = at_table(&view, &mut memory);
    assert_eq!(request.hunts, 1);
    assert!(request.hunt_mine);
    // The same attack in later views is no new hunt.
    view.seq += 1;
    assert_eq!(at_table(&view, &mut memory).hunts, 1);
    // Combat ends and a second attack comes in the same turn: no new call.
    view.seq += 1;
    view.combat.attackers.clear();
    at_table(&view, &mut memory);
    view.seq += 1;
    attack(&mut view, 1);
    assert_eq!(at_table(&view, &mut memory).hunts, 1, "one call a turn");
    // The next turn, the opponent's attack.
    view.seq += 1;
    view.combat.attackers.clear();
    view.turn += 1;
    view.active = PlayerId::new(1);
    at_table(&view, &mut memory);
    view.seq += 1;
    attack(&mut view, 1);
    let request = at_table(&view, &mut memory);
    assert_eq!(request.hunts, 2);
    assert!(!request.hunt_mine);

    view.seq += 1;
    view.monarch = Some(PlayerId::new(1));
    assert_eq!(at_table(&view, &mut memory).monarchs, 1);
    view.seq += 1;
    assert_eq!(at_table(&view, &mut memory).monarchs, 1);

    let mut big = token(5, 1, "Fireball", 0, 0);
    big.mana_value = 7;
    view.seq += 1;
    view.stack = vec![big];
    assert_eq!(at_table(&view, &mut memory).spells, 1);
    view.seq += 1;
    assert_eq!(
        at_table(&view, &mut memory).spells,
        1,
        "the same spell is one accent"
    );
}

/// Activity is a burst on a new snapshot only, decaying over seconds; a
/// repeated snapshot is not counted twice; leaving the table forgets it.
#[test]
fn activity_decays_and_a_repeated_snapshot_is_not_counted() {
    let mut memory = Memory::default();
    let mut view = quiet();
    let calm = direct(
        Place::Table,
        Some(&view),
        None,
        MusicTheme::Thorn,
        &mut memory,
        0.1,
    )
    .tension;
    view.seq += 1;
    view.seats[0].life -= 7;
    let peak = direct(
        Place::Table,
        Some(&view),
        None,
        MusicTheme::Thorn,
        &mut memory,
        0.1,
    )
    .tension;
    let again = direct(
        Place::Table,
        Some(&view),
        None,
        MusicTheme::Thorn,
        &mut memory,
        0.0,
    )
    .tension;
    let later = direct(
        Place::Table,
        Some(&view),
        None,
        MusicTheme::Thorn,
        &mut memory,
        9.0,
    )
    .tension;
    assert!(peak > calm + 0.2, "{calm} → {peak}");
    assert!(
        (again - peak).abs() < 1e-6,
        "the same snapshot again adds nothing"
    );
    assert!(later < peak && later > calm, "decays: {later}");
    direct(
        Place::Lobby,
        None,
        None,
        MusicTheme::Thorn,
        &mut memory,
        0.1,
    );
    assert!(memory.activity.abs() < f32::EPSILON && memory.seq.is_none());
}

#[test]
fn rotation_never_repeats_or_skips_when_arrival_counters_wrap() {
    for seed in [0, 1, 14, 240, 255] {
        let mut memory = Memory::seeded(seed);
        for game in 0..600 {
            let lobby = direct(
                Place::Lobby,
                None,
                None,
                MusicTheme::Rotating,
                &mut memory,
                0.016,
            );
            assert_eq!(
                lobby.theme,
                Theme::ALL[(usize::from(seed) + game) % Theme::ALL.len()]
            );
            direct(
                Place::Opening,
                None,
                None,
                MusicTheme::Rotating,
                &mut memory,
                0.016,
            );
        }
    }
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
        assert_eq!(usize::from(req.stack_depth), depth as usize);
        assert_eq!(ScoreRequest::unpack(req.pack()), req);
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
    let after_resolve = direct(
        Place::Table,
        Some(&view),
        None,
        MusicTheme::Thorn,
        &mut memory,
        0.1,
    );
    assert_eq!(after_resolve.stack_depth, 0);
    assert!(after_resolve.epicness() < last_epic);
    let settled = direct(
        Place::Table,
        Some(&view),
        None,
        MusicTheme::Thorn,
        &mut memory,
        12.0,
    );
    assert!(
        settled.epicness() < 0.12,
        "settled back to calm: {}",
        settled.epicness()
    );
}

/// Plays `seconds` of one view at the table in half-second frames, and
/// returns how many stingers were asked for and the last request.
fn hold(
    view: &mut PlayerView,
    memory: &mut Memory,
    theme: MusicTheme,
    seconds: f32,
) -> (usize, ScoreRequest) {
    view.seq += 1;
    let mut fired = 0;
    let mut before = memory.stingers;
    let mut last = ScoreRequest::default();
    let mut elapsed = 0.0;
    while elapsed < seconds {
        last = direct(Place::Table, Some(view), None, theme, memory, 0.5);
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
    let (fired, last) = hold(&mut quiet(), &mut memory, MusicTheme::Saga, 600.0);
    assert_eq!(fired, 0);
    assert_eq!(last.recorded, crate::music::RECORDED);
}

/// One lethal swing after the grace asks for exactly one stinger, the epic
/// one, although the lethal board, the attack and the epicness each rise.
#[test]
fn a_lethal_swing_fires_one_epic_stinger() {
    if !crate::music::RECORDED {
        return;
    }
    let mut memory = Memory::default();
    let (fired, _) = hold(&mut quiet(), &mut memory, MusicTheme::Saga, 30.0);
    assert_eq!(fired, 0);
    let mut view = lethal_board();
    let (fired, last) = hold(&mut view, &mut memory, MusicTheme::Saga, 5.0);
    assert_eq!(fired, 1, "the board reads lethal");
    assert!(last.stinger_epic);
    attack(&mut view, 1);
    view.seats[1].life = 4;
    let (fired, _) = hold(&mut view, &mut memory, MusicTheme::Saga, 10.0);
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
    if !crate::music::RECORDED {
        return;
    }
    let mut memory = Memory::default();
    let saga = MusicTheme::Saga;
    hold(&mut quiet(), &mut memory, saga, 30.0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, saga, 2.0);
    assert_eq!(fired, 1);
    hold(&mut quiet(), &mut memory, saga, 10.0);
    let (fired, _) = hold(&mut charge(), &mut memory, saga, 2.0);
    assert_eq!(fired, 0, "12 s after the first");
    let (fired, _) = hold(&mut charge(), &mut memory, saga, 60.0);
    assert_eq!(fired, 0, "a peak that stays is no new edge");
    hold(&mut quiet(), &mut memory, saga, 1.0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, saga, 2.0);
    assert_eq!(fired, 0, "lethal has had its stinger this game");
    hold(&mut quiet(), &mut memory, saga, 1.0);
    let (fired, last) = hold(&mut doomed(), &mut memory, saga, 2.0);
    assert_eq!(fired, 1, "past the cooldown, a new epic cause plays");
    assert!(last.stinger_epic);
    hold(&mut quiet(), &mut memory, saga, 1.0);
    let (fired, _) = hold(&mut charge(), &mut memory, saga, 2.0);
    assert_eq!(fired, 0, "inside the new cooldown");
    const { assert!(STINGER_COOLDOWN >= 45.0) };
}

/// A stalled board that reads lethal on one player's turn and not on the
/// other's, for ten minutes, plays the epic stinger once; the next game
/// may play it again.
#[test]
fn a_standoff_plays_its_stinger_once() {
    if !crate::music::RECORDED {
        return;
    }
    let mut memory = Memory::default();
    let saga = MusicTheme::Saga;
    hold(&mut quiet(), &mut memory, saga, 30.0);
    let mut view = lethal_board();
    let mut fired = 0;
    for turn in 0..20 {
        view.active = PlayerId::new(turn % 2);
        fired += hold(&mut view, &mut memory, saga, 30.0).0;
    }
    assert_eq!(fired, 1);
    direct(Place::Lobby, None, None, saga, &mut memory, 0.5);
    direct(Place::Opening, None, None, saga, &mut memory, 0.5);
    hold(&mut quiet(), &mut memory, saga, 30.0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, saga, 2.0);
    assert_eq!(fired, 1, "a new game");
}

/// Nothing in a game's first twenty seconds, and the edge is not saved up.
#[test]
fn no_stinger_in_the_first_twenty_seconds() {
    let mut memory = Memory::default();
    direct(
        Place::Opening,
        None,
        None,
        MusicTheme::Saga,
        &mut memory,
        0.5,
    );
    let (fired, _) = hold(&mut quiet(), &mut memory, MusicTheme::Saga, 5.0);
    assert_eq!(fired, 0);
    let (fired, _) = hold(&mut lethal_board(), &mut memory, MusicTheme::Saga, 40.0);
    assert_eq!(fired, 0, "lethal from second five: inside the grace");
    const { assert!(STINGER_GRACE >= 20.0) };
}

/// A synthesised theme never asks for a stinger.
#[test]
fn a_synth_theme_has_no_stinger() {
    let mut memory = Memory::default();
    hold(&mut quiet(), &mut memory, MusicTheme::Thorn, 30.0);
    let (fired, last) = hold(&mut lethal_board(), &mut memory, MusicTheme::Thorn, 5.0);
    assert_eq!(fired, 0);
    assert!(!last.recorded);
}

/// A lesser peak, this seat's own attack on a player at low life, asks for
/// the call; the stinger counter survives a return to the lobby.
#[test]
fn a_decisive_attack_fires_the_call() {
    if !crate::music::RECORDED {
        return;
    }
    let mut memory = Memory::default();
    let mut view = quiet();
    view.seats[1].life = 4;
    let (fired, _) = hold(&mut view, &mut memory, MusicTheme::Saga, 30.0);
    assert_eq!(fired, 0, "low life alone is no peak");
    attack(&mut view, 1);
    let (fired, last) = hold(&mut view, &mut memory, MusicTheme::Saga, 3.0);
    assert_eq!(fired, 1);
    assert!(!last.stinger_epic, "the call, not the epic");
    let lobby = direct(Place::Lobby, None, None, MusicTheme::Saga, &mut memory, 0.5);
    assert_eq!(lobby.stingers, last.stingers, "kept, so nothing replays");
}
