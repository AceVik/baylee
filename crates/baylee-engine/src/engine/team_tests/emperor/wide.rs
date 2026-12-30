use super::super::{star::resolve_as, theirs};
use super::{
    EmperorSettings, Engine, Game, LoopPolicy, PlayerAction, RegistryLookup, SpecialGameType,
    combat::deploy, p, preset,
};
use crate::{
    choice::Pending,
    engine::testkit::{
        cast_from_hand, keep_mulligans, pass_until, reach_their_main_phase, stack_is_empty,
    },
    win::{EndReason, Victor},
};
use baylee_cards_dsl::Effect;
use baylee_core::{
    generated::index::{GRIZZLY_BEARS, JACE_BELEREN, LIGHTNING_BOLT, MOUNTAIN},
    ids::Defender,
};

fn game(policy: LoopPolicy) -> Game {
    let seed = (0..100)
        .find(|&n| crate::rng::GameRng::new(n).below(2) == 0)
        .unwrap();
    let mut table = preset(seed, &[GRIZZLY_BEARS, MOUNTAIN]);
    table.house_rules.game_type = Some(SpecialGameType::Emperor(EmperorSettings::default()));
    table.house_rules.loop_policy = policy;
    // Let each player draw and pass through cleanup without discarding.
    table.house_rules.opening = (0..6)
        .map(|seat| baylee_core::preset::SeatOpening {
            cards: 6,
            ..table.house_rules.opening_for(seat)
        })
        .collect();
    table.seats[4].starting_battlefield[1].card = JACE_BELEREN;
    for entry in &mut table.seats[2].deck {
        entry.card = LIGHTNING_BOLT;
    }
    let mut g = Engine::new(&table, RegistryLookup).unwrap();
    keep_mulligans(&mut g);
    assert_eq!(g.state.starting_player, p(1));
    assert!(g.state.is_emperor_game());
    assert!(!g.state.limits_range());
    g
}

#[test]
fn a_general_bolts_the_far_emperor_but_can_only_attack_the_near_general() {
    let mut g = game(LoopPolicy::RunOnceThenBreak);
    let me = p(2);
    reach_their_main_phase(&mut g, me);
    let life = g.state.players[4].life;
    cast_from_hand(&mut g, me, LIGHTNING_BOLT);
    let Pending::ChooseTargets {
        player_options,
        options,
        ..
    } = g.pending()
    else {
        panic!()
    };
    assert_eq!(player_options.len(), 6);
    assert!(options.contains(&theirs(&g, p(4), GRIZZLY_BEARS)));
    g.apply(
        me,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p(4)],
        },
    )
    .unwrap();
    pass_until(&mut g, stack_is_empty);
    assert_eq!(g.state.players[4].life, life - 3);
    pass_until(&mut g, |g| {
        matches!(g.pending(), Pending::ChooseAttackers { .. })
    });
    let bear = theirs(&g, me, GRIZZLY_BEARS);
    let attack = |target| PlayerAction::DeclareAttackers {
        attackers: vec![(bear, target)],
    };
    assert!(g.apply(me, attack(Defender::Player(p(4)))).is_err());
    let far = theirs(&g, p(4), GRIZZLY_BEARS);
    assert!(g.apply(me, attack(Defender::Planeswalker(far))).is_err());
    let jace = theirs(&g, p(4), JACE_BELEREN);
    assert!(g.apply(me, attack(Defender::Planeswalker(jace))).is_err());
    g.apply(me, attack(Defender::Player(p(3)))).unwrap();
}

#[test]
fn losing_both_guards_opens_two_flanks_but_only_one_defender() {
    let mut g = game(LoopPolicy::RunOnceThenBreak);
    for seat in [0, 2] {
        g.apply(p(seat), PlayerAction::Concede).unwrap();
    }
    pass_until(&mut g, |g| g.state.choosing_defender());
    assert!(
        matches!(g.pending(), Pending::ChoosePlayer { options, .. } if options == &[p(3), p(5)])
    );
    g.apply(p(1), PlayerAction::ChoosePlayer(p(5))).unwrap();
    assert!(!g.state.choosing_defender());
    pass_until(&mut g, |g| {
        matches!(g.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        matches!(g.pending(), Pending::ChooseAttackers { defenders, .. } if defenders == &[Defender::Player(p(5))])
    );
}

#[test]
fn a_deployed_creature_attacks_on_its_new_controllers_next_turn() {
    let mut g = game(LoopPolicy::RunOnceThenBreak);
    let bear = deploy(&mut g);
    pass_until(&mut g, stack_is_empty);
    assert_eq!(g.state.object(bear).unwrap().controller, p(0));
    for seat in [2, 3, 4, 5, 0] {
        reach_their_main_phase(&mut g, p(seat));
    }
    pass_until(&mut g, |g| {
        matches!(g.pending(), Pending::ChooseAttackers { .. })
    });
    g.apply(
        p(0),
        PlayerAction::DeclareAttackers {
            attackers: vec![(bear, Defender::Player(p(5)))],
        },
    )
    .unwrap();
}

#[test]
fn new_neighbours_can_fight_immediately_and_emperor_loss_eliminates_the_team() {
    let mut g = game(LoopPolicy::RunOnceThenBreak);
    g.apply(p(2), PlayerAction::Concede).unwrap();
    assert_eq!(
        crate::combat::defender_options(&g.state, p(3)),
        [Defender::Player(p(1))]
    );
    g.apply(p(1), PlayerAction::Concede).unwrap();
    assert!(g.state.has_left(p(0)));
    assert_eq!(g.game_result().unwrap().winner, Some(Victor::Team(2)));
}

#[test]
fn results_and_loop_policy_are_those_of_an_ordinary_team_table() {
    let mut table = preset(0, &[]);
    table.house_rules.game_type = Some(SpecialGameType::Emperor(EmperorSettings::default()));
    table.house_rules.loop_policy = LoopPolicy::Off;
    assert!(
        Engine::<_, crate::engine::NoLoopDetection>::with_detection(&table, RegistryLookup).is_ok()
    );
    let mut g = game(LoopPolicy::RunOnceThenBreak);
    assert!(!g.on_loop_detected(2));
    assert_eq!(g.loops_broken(), 1);
    resolve_as(&mut g, p(0), vec![Effect::WinGame]);
    assert_eq!(g.game_result().unwrap().winner, Some(Victor::Team(1)));
    assert_eq!(g.game_result().unwrap().reason, EndReason::EffectWin);
    for by_loop in [false, true] {
        let mut g = game(LoopPolicy::CompRulesDraw);
        if by_loop {
            assert!(g.on_loop_detected(2));
            assert!(
                matches!(g.pending(), Pending::GameOver(result) if result.reason == EndReason::Draw)
            );
        } else {
            resolve_as(&mut g, p(0), vec![Effect::DrawGame]);
            assert_eq!(g.game_result().unwrap().reason, EndReason::Draw);
        }
        assert!(g.state.emperor_drawn().unwrap().is_empty());
    }
}
