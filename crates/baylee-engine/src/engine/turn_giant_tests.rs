//! Shared turns through ordinary priority, untap, draw and cleanup questions.

use super::testkit::{Duel, RegistryLookup, basic_forest, keep_mulligans, pass_until};
use super::*;
use crate::choice::ChoicePrompt;
use crate::turn::DayNight;
use baylee_core::generated::index;

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const C: PlayerId = PlayerId::new(2);
const D: PlayerId = PlayerId::new(3);

type Game = Engine<RegistryLookup>;

fn table() -> Duel {
    Duel::table(805, basic_forest(), 4)
        .team(0, 1)
        .team(1, 1)
        .team(2, 2)
        .team(3, 2)
        .house_rules(HouseRules {
            two_headed_giant: true,
            ..crate::engine::testkit::house_rules()
        })
}

fn main_phase(game: &mut Game, turn: u32) {
    pass_until(game, |e| {
        e.state().turn.number == turn && e.state().turn.phase == Phase::FirstMain
    });
}

fn hands(game: &Game) -> [usize; 4] {
    [A, B, C, D].map(|head| game.state().zones.list(ZoneLocation::Hand(head)).len())
}

#[test]
fn each_head_has_a_land_play_and_both_skip_only_the_opening_draw_step() {
    let forest = basic_forest();
    let mut game = table()
        .hand(0, &[forest, forest])
        .hand(1, &[forest])
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    assert_eq!(hands(&game), [2, 1, 0, 0]);
    assert_eq!(game.state().per_turn.hand_size_at_start, 2);
    assert_eq!(game.state().per_turn.other_head.hand_size_at_start, 1);
    for head in [A, B] {
        pass_until(&mut game, |e| e.pending().asked() == Some(head));
        let card = game.state().zones.list(ZoneLocation::Hand(head))[0];
        game.apply(head, PlayerAction::PlayLand { card }).unwrap();
        assert_eq!(
            game.state().players[usize::from(head.get())].lands_played_this_turn,
            1
        );
    }
    main_phase(&mut game, 2);
    assert_eq!(game.state().turn.active, C);
    assert_eq!(hands(&game), [1, 0, 1, 1]);
    assert!(game.state().per_turn.drew_in_draw_step);
    assert!(game.state().per_turn.other_head.drew_in_draw_step);
    main_phase(&mut game, 3);
    assert_eq!(game.state().turn.active, A);
    assert_eq!(hands(&game), [2, 1, 1, 1]);
    assert_eq!(game.state().per_turn.untapped_lands_at_start, 1);
    assert_eq!(game.state().per_turn.other_head.untapped_lands_at_start, 1);
    for head in [A, B] {
        let player = &game.state().players[usize::from(head.get())];
        assert_eq!(player.turns_started, 2);
        assert_eq!(player.lands_played_this_turn, 0);
        assert!(player.last_turn_acted);
    }
}

#[test]
fn ordinary_teams_still_take_individual_turns_and_draw_on_turn_one() {
    let mut game = table()
        .house_rules(crate::engine::testkit::house_rules())
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    assert_eq!(hands(&game), [1, 0, 0, 0]);
    main_phase(&mut game, 2);
    assert_eq!(game.state().turn.active, B);
    assert_eq!(hands(&game), [1, 1, 0, 0]);
    assert_eq!(
        game.state().per_turn.other_head,
        crate::state::per_turn::OtherHead::default()
    );
}

#[test]
fn replacing_one_draw_does_not_skip_the_other_heads_draw() {
    let mut game = table()
        .battlefield(2, &[index::ISLAND_SANCTUARY])
        .battlefield(3, &[index::ISLAND_SANCTUARY])
        .start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(game.pending().asked(), Some(C));
    game.apply(C, PlayerAction::YesNo(true)).unwrap();
    assert_eq!(hands(&game), [0; 4]);
    assert_eq!(game.pending().asked(), Some(D));
    game.apply(D, PlayerAction::YesNo(false)).unwrap();
    main_phase(&mut game, 2);
    assert_eq!(hands(&game), [0, 0, 0, 1]);
    assert!(!game.state().per_turn.drew_in_draw_step);
    assert!(game.state().per_turn.other_head.drew_in_draw_step);
}

#[test]
fn each_head_chooses_under_an_untap_limit_before_anything_untaps() {
    let forest = basic_forest();
    let mut game = table()
        .battlefield(0, &[index::WINTER_ORB])
        .battlefield(2, &[forest, forest])
        .battlefield(3, &[forest, forest, forest])
        .start();
    keep_mulligans(&mut game);
    let lands: Vec<_> = game
        .state()
        .battlefield_seen()
        .filter(|&id| game.state().object(id).unwrap().controller != A)
        .collect();
    for &id in &lands {
        game.state.set_tapped(id, true);
    }
    pass_until(&mut game, |e| e.state().turn.number == 2);
    let mut chosen = Vec::new();
    for head in [C, D] {
        let Pending::ChooseCards {
            player,
            prompt: ChoicePrompt::Untap,
            options,
            min: 1,
            max: 1,
            ..
        } = game.pending()
        else {
            panic!("expected an untap choice, got {:?}", game.pending());
        };
        assert_eq!(*player, head);
        assert!(
            options
                .iter()
                .all(|&id| game.state().object(id).unwrap().controller == head)
        );
        assert!(lands.iter().all(|&id| {
            game.state()
                .object(id)
                .unwrap()
                .status
                .contains(Status::TAPPED)
        }));
        let untap = options[0];
        chosen.push(untap);
        game.apply(
            head,
            PlayerAction::ChooseObjects {
                objects: vec![untap],
            },
        )
        .unwrap();
    }
    for id in lands {
        assert_eq!(
            game.state()
                .object(id)
                .unwrap()
                .status
                .contains(Status::TAPPED),
            !chosen.contains(&id)
        );
    }
}

#[test]
fn both_cleanup_choices_precede_the_discards() {
    let forest = basic_forest();
    let mut game = table().hand(0, &[forest; 8]).hand(1, &[forest; 9]).start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    for (head, count) in [(A, 1), (B, 2)] {
        assert_eq!(hands(&game), [8, 9, 0, 0]);
        assert!(
            matches!(game.pending(), Pending::DiscardChoice { player, count: n } if *player == head && *n == count)
        );
        if head == B {
            let objects = game.state().zones.list(ZoneLocation::Hand(A))[..2].to_vec();
            assert!(
                game.apply(B, PlayerAction::ChooseObjects { objects })
                    .is_err()
            );
            assert_eq!(hands(&game), [8, 9, 0, 0]);
        }
        let objects =
            game.state().zones.list(ZoneLocation::Hand(head))[..usize::from(count)].to_vec();
        game.apply(head, PlayerAction::ChooseObjects { objects })
            .unwrap();
    }
    assert_eq!(game.state().turn.number, 2);
    assert_eq!(hands(&game), [7, 7, 0, 0]);
}

#[test]
fn extra_turn_and_skip_follow_the_team_and_resume_normal_order() {
    let mut game = table().start();
    keep_mulligans(&mut game);
    game.state.extra_turns.push_front(D);
    main_phase(&mut game, 2);
    assert_eq!(game.state().turn.active, C);
    assert_eq!(hands(&game), [0, 0, 1, 1]);
    main_phase(&mut game, 3);
    assert_eq!(
        game.state().turn.active,
        C,
        "normal turn follows the extra turn"
    );
    assert_eq!(hands(&game), [0, 0, 2, 2]);
    game.state.players[1].turns_to_skip = 1;
    main_phase(&mut game, 4);
    assert_eq!(game.state().turn.active, C);
    assert_eq!(game.state().players[1].turns_to_skip, 0);
    assert_eq!(hands(&game), [0, 0, 3, 3]);
}

#[test]
fn night_needs_two_spells_by_one_head_to_become_day() {
    let mut game = table().start();
    keep_mulligans(&mut game);
    game.state.become_night();
    game.state.per_turn.spells_cast[0] = 1;
    game.state.per_turn.spells_cast[1] = 1;
    main_phase(&mut game, 2);
    assert_eq!(game.state().day_night, Some(DayNight::Night));
    game.state.per_turn.spells_cast[3] = 2;
    main_phase(&mut game, 3);
    assert_eq!(game.state().day_night, Some(DayNight::Day));
}
