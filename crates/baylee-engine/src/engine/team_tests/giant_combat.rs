//! One declaration for each team (CR 805.10), with individual controllers.

use super::{Engine, HouseRules, Pending, PlayerAction, PlayerId, RegistryLookup, theirs};
use crate::choice::PaymentStep;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::engine::testkit::{Duel, keep_mulligans, pass_until, reach_main_phase};
use crate::object::Status;
use crate::turn::Phase;
use baylee_cards_dsl::{Duration, Filter, Modifier};
use baylee_core::generated::index::{BOG_WRAITH, FOREST, GRIZZLY_BEARS, SWAMP, VIASHINO_RUNNER};
use baylee_core::ids::{CardIndex, Defender, EffectId, ObjectId};

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const ALLY: PlayerId = PlayerId::new(2);
const FOE: PlayerId = PlayerId::new(3);

type Game = Engine<RegistryLookup>;

fn game(creature: CardIndex) -> Game {
    game_with_defender(creature, &[GRIZZLY_BEARS, FOREST])
}

fn game_with_defender(creature: CardIndex, defending: &[CardIndex]) -> Game {
    let mut engine = Duel::table(805_010, FOREST, 4)
        .team(0, 1)
        .team(1, 2)
        .team(2, 1)
        .team(3, 2)
        .battlefield(0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(1, defending)
        .battlefield(2, &[creature, FOREST])
        .battlefield(3, &[GRIZZLY_BEARS, SWAMP])
        .house_rules(HouseRules {
            two_headed_giant: true,
            ..crate::engine::testkit::house_rules()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, A);
    engine
}

fn attack(game: &mut Game, attackers: Vec<(ObjectId, Defender)>) {
    pass_until(game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    game.apply(A, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

fn block_offer(game: &mut Game) -> &[crate::choice::BlockOption] {
    pass_until(game, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers {
        player: B,
        blockers,
        ..
    } = game.pending()
    else {
        panic!("the defending captain should declare all blocks");
    };
    blockers
}

#[test]
fn both_heads_attack_and_one_can_defend_the_other() {
    let mut game = game(GRIZZLY_BEARS);
    let mine = theirs(&game, A, GRIZZLY_BEARS);
    let ally = theirs(&game, ALLY, GRIZZLY_BEARS);
    let blocker = theirs(&game, FOE, GRIZZLY_BEARS);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers {
        player: A,
        attackers,
        defenders,
        ..
    } = game.pending()
    else {
        panic!("expected the attacking captain");
    };
    assert_eq!(attackers.len(), 2);
    assert!(attackers.contains(&mine) && attackers.contains(&ally));
    assert_eq!(defenders, &[Defender::Player(B), Defender::Player(FOE)]);
    let declaration = vec![(mine, Defender::Player(B)), (ally, Defender::Player(FOE))];
    assert!(
        game.apply(
            ALLY,
            PlayerAction::DeclareAttackers {
                attackers: declaration.clone()
            }
        )
        .is_err()
    );
    attack(&mut game, declaration);
    assert!(
        game.state
            .per_turn
            .attacked_players
            .items
            .contains(&(ALLY, FOE))
    );
    let offers = block_offer(&mut game);
    assert_eq!(offers.len(), 2);
    assert!(
        offers
            .iter()
            .all(|o| o.attackers.contains(&mine) && o.attackers.contains(&ally))
    );
    game.apply(
        B,
        PlayerAction::DeclareBlockers {
            blockers: vec![(blocker, mine)],
        },
    )
    .unwrap();
    assert!(matches!(game.pending(), Pending::Priority { .. }));
    pass_until(&mut game, |e| e.state.turn.phase == Phase::SecondMain);
    assert_eq!(game.state.players[1].life, 28);
    assert_eq!(game.state.players[3].life, 28);
    assert_eq!(game.state.per_turn.damage_dealt_to[1], 0);
    assert_eq!(game.state.per_turn.damage_dealt_to[3], 2);
    for (seat, attacker, defender) in [(0, mine, B), (2, ally, FOE)] {
        let history = &game.state.players[seat].last_combat_attacked;
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].0.object, attacker);
        assert_eq!(history[0].1, defender);
    }
}

#[test]
fn each_opponent_attacking_triggers_separately() {
    let mut game = game_with_defender(
        GRIZZLY_BEARS,
        &[baylee_core::generated::index::EVER_WATCHING_THRESHOLD],
    );
    let mine = theirs(&game, A, GRIZZLY_BEARS);
    let ally = theirs(&game, ALLY, GRIZZLY_BEARS);
    attack(
        &mut game,
        vec![(mine, Defender::Player(B)), (ally, Defender::Player(B))],
    );
    block_offer(&mut game);
    assert_eq!(
        game.state
            .zones
            .list(crate::zone::ZoneLocation::Hand(B))
            .len(),
        2
    );
}

#[test]
fn menace_counts_blockers_across_both_heads() {
    let mut game = game(VIASHINO_RUNNER);
    let runner = theirs(&game, ALLY, VIASHINO_RUNNER);
    attack(&mut game, vec![(runner, Defender::Player(FOE))]);
    let blocks: Vec<_> = block_offer(&mut game)
        .iter()
        .map(|option| (option.blocker, runner))
        .collect();
    assert_eq!(blocks.len(), 2);
    assert!(
        game.apply(
            B,
            PlayerAction::DeclareBlockers {
                blockers: vec![blocks[0]]
            }
        )
        .is_err()
    );
    game.apply(B, PlayerAction::DeclareBlockers { blockers: blocks })
        .unwrap();
    assert_eq!(game.state.combat.blockers_of(runner).len(), 2);
}

#[test]
fn defensive_banding_lets_the_attacked_head_assign_damage() {
    let mut game = game_with_defender(
        GRIZZLY_BEARS,
        &[baylee_core::generated::index::BENALISH_HERO],
    );
    let mine = theirs(&game, A, GRIZZLY_BEARS);
    attack(&mut game, vec![(mine, Defender::Player(FOE))]);
    let blockers = block_offer(&mut game)
        .iter()
        .map(|o| (o.blocker, mine))
        .collect();
    game.apply(B, PlayerAction::DeclareBlockers { blockers })
        .unwrap();
    let owed = crate::combat::divisions_owed(game.state(), false, false);
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0].chooser, FOE);
}

#[test]
fn landwalk_reads_the_attacked_head_for_every_blocker() {
    for (target, count) in [(B, 2), (FOE, 0)] {
        let mut game = game(BOG_WRAITH);
        let wraith = theirs(&game, ALLY, BOG_WRAITH);
        attack(&mut game, vec![(wraith, Defender::Player(target))]);
        assert_eq!(block_offer(&mut game).len(), count);
    }
}

fn impose(game: &mut Game, modifier: Modifier) {
    let timestamp = game.state.next_timestamp();
    game.state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: None,
        controller: B,
        origin: EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp,
        duration: Duration::Indefinitely,
        filter: EffectFilter::Dsl(&Filter::Any),
        modifier,
    });
}

fn pay_one(game: &mut Game, player: PlayerId, land: CardIndex) {
    assert_eq!(game.payment_window().unwrap().0, player);
    let source = theirs(game, player, land);
    game.apply(
        player,
        PlayerAction::PayWindow {
            steps: vec![PaymentStep::ActivateManaAbility { source }],
        },
    )
    .unwrap();
}

#[test]
fn both_controllers_pay_attack_taxes_or_neither_attacks() {
    for decline in [false, true] {
        let mut game = game(GRIZZLY_BEARS);
        impose(&mut game, Modifier::AttackTaxMana { mana: 1 });
        let mine = theirs(&game, A, GRIZZLY_BEARS);
        let ally = theirs(&game, ALLY, GRIZZLY_BEARS);
        attack(
            &mut game,
            vec![(mine, Defender::Player(B)), (ally, Defender::Player(B))],
        );
        pay_one(&mut game, A, FOREST);
        assert!(!game.state.combat.is_attacking(mine));
        if decline {
            game.apply(ALLY, PlayerAction::PassPriority).unwrap();
            assert!(matches!(
                game.pending(),
                Pending::ChooseAttackers { player: A, .. }
            ));
        } else {
            pay_one(&mut game, ALLY, FOREST);
        }
        for seat in [A, ALLY] {
            let land = theirs(&game, seat, FOREST);
            assert_eq!(
                game.state
                    .object(land)
                    .unwrap()
                    .status
                    .contains(Status::TAPPED),
                !decline
            );
            assert_eq!(
                game.state.players[usize::from(seat.get())]
                    .mana_pool
                    .total(),
                0
            );
        }
        assert_eq!(game.state.combat.is_attacking(mine), !decline);
        assert_eq!(game.state.combat.is_attacking(ally), !decline);
    }
}

#[test]
fn permanent_costs_ask_the_controller_and_exclude_the_captains_land() {
    let mut game = game(GRIZZLY_BEARS);
    impose(
        &mut game,
        Modifier::CantAttackUnlessYouTap {
            count: 1,
            filter: &Filter::LAND,
        },
    );
    impose(
        &mut game,
        Modifier::CantBlockUnlessYouTap {
            count: 1,
            filter: &Filter::LAND,
        },
    );
    let ally = theirs(&game, ALLY, GRIZZLY_BEARS);
    let blocker = theirs(&game, FOE, GRIZZLY_BEARS);
    attack(&mut game, vec![(ally, Defender::Player(B))]);
    for (payer, land) in [(ALLY, FOREST), (FOE, SWAMP)] {
        if payer == FOE {
            block_offer(&mut game);
            game.apply(
                B,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(blocker, ally)],
                },
            )
            .unwrap();
        }
        let id = theirs(&game, payer, land);
        let Pending::ChooseCards {
            player, options, ..
        } = game.pending()
        else {
            panic!("expected a tap cost");
        };
        assert_eq!(*player, payer);
        assert_eq!(options, &[id]);
        game.apply(payer, PlayerAction::ChooseObjects { objects: vec![id] })
            .unwrap();
        assert!(
            game.state
                .object(id)
                .unwrap()
                .status
                .contains(Status::TAPPED)
        );
    }
}

#[test]
fn a_partner_blocker_pays_its_own_tax() {
    let mut game = game(GRIZZLY_BEARS);
    impose(&mut game, Modifier::CantBlockUnlessPayMana(1));
    let mine = theirs(&game, A, GRIZZLY_BEARS);
    let blocker = theirs(&game, FOE, GRIZZLY_BEARS);
    attack(&mut game, vec![(mine, Defender::Player(B))]);
    block_offer(&mut game);
    game.apply(
        B,
        PlayerAction::DeclareBlockers {
            blockers: vec![(blocker, mine)],
        },
    )
    .unwrap();
    pay_one(&mut game, FOE, SWAMP);
    assert_eq!(game.state.combat.blockers_of(mine), vec![blocker]);
}
