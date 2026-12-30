use super::*;
use crate::choice::PaymentStep;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use baylee_cards_dsl::{Duration, Filter, Modifier};
use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS};
use baylee_core::ids::{Defender, EffectId};

fn board() -> Game {
    let board = [GRIZZLY_BEARS, FOREST];
    let mut game = table(A)
        .battlefield(0, &board)
        .battlefield(1, &board)
        .battlefield(2, &board)
        .battlefield(3, &board)
        .start();
    keep_mulligans(&mut game);
    main_phase(&mut game, 1);
    game
}

fn impose(game: &mut Game, modifier: Modifier) {
    let timestamp = game.state.next_timestamp();
    game.state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: None,
        controller: A,
        origin: EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp,
        duration: Duration::Indefinitely,
        filter: EffectFilter::Dsl(&Filter::Any),
        modifier,
    });
}

fn permanent(game: &Game, p: PlayerId, card: baylee_core::ids::CardIndex) -> ObjectId {
    game.state()
        .battlefield_seen()
        .find(|&id| {
            game.state()
                .object(id)
                .is_some_and(|o| o.controller == p && o.card.is_some_and(|c| c.index == card))
        })
        .unwrap()
}

#[test]
fn one_declaration_includes_all_three_and_an_ally_can_block_for_another() {
    let mut game = board();
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let boss = permanent(&game, A, GRIZZLY_BEARS);
    let blocker = permanent(&game, D, GRIZZLY_BEARS);
    game.apply(
        A,
        PlayerAction::DeclareAttackers {
            attackers: vec![(boss, Defender::Player(C))],
        },
    )
    .unwrap();
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        matches!(game.pending(), Pending::ChooseBlockers{ player:B, blockers,.. } if blockers.len()==3 && blockers.iter().all(|b|b.attackers.contains(&boss)))
    );
    let blocks = PlayerAction::DeclareBlockers {
        blockers: vec![(blocker, boss)],
    };
    assert!(game.apply(D, blocks.clone()).is_err());
    game.apply(B, blocks).unwrap();
    main_phase(&mut game, 2);
    assert_eq!(game.state().players[2].life, 20);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        matches!(game.pending(), Pending::ChooseAttackers{player:B,attackers,..} if attackers.len()==2)
    );
}

#[test]
fn the_next_ally_declares_after_the_leader_leaves() {
    let mut game = board();
    main_phase(&mut game, 2);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { player: B, .. })
    });
    game.apply(B, PlayerAction::Concede).unwrap();
    assert!(
        matches!(game.pending(),Pending::ChooseAttackers{player:C,attackers,..} if attackers.len()==2)
    );
    let creature = permanent(&game, D, GRIZZLY_BEARS);
    game.apply(
        C,
        PlayerAction::DeclareAttackers {
            attackers: vec![(creature, Defender::Player(A))],
        },
    )
    .unwrap();
    assert_eq!(game.state.combat.attackers().len(), 1);
}

#[test]
fn a_departure_in_a_tax_window_returns_the_other_players_mana() {
    let mut game = board();
    main_phase(&mut game, 2);
    impose(&mut game, Modifier::AttackTaxMana { mana: 1 });
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers = [B, C, D].map(|p| (permanent(&game, p, GRIZZLY_BEARS), Defender::Player(A)));
    game.apply(
        B,
        PlayerAction::DeclareAttackers {
            attackers: attackers.to_vec(),
        },
    )
    .unwrap();
    let source = permanent(&game, B, FOREST);
    game.apply(
        B,
        PlayerAction::PayWindow {
            steps: vec![PaymentStep::ActivateManaAbility { source }],
        },
    )
    .unwrap();
    assert_eq!(game.payment_window().unwrap().0, C);
    game.apply(C, PlayerAction::Concede).unwrap();
    assert!(game.payment_window().is_none());
    assert_eq!(game.state.players[1].mana_pool.total(), 0);
    assert!(
        !game
            .state
            .object(source)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert!(
        matches!(game.pending(),Pending::ChooseAttackers{player:B,attackers,..} if attackers.len()==2)
    );
}

#[test]
fn a_private_mana_source_changes_neither_the_attack_offer_nor_the_payment_stop() {
    let mut observations = Vec::new();
    for card in [FOREST, baylee_core::generated::index::ELVISH_SPIRIT_GUIDE] {
        let mut game = table(A)
            .battlefield(3, &[GRIZZLY_BEARS])
            .hand(3, &[card])
            .start();
        keep_mulligans(&mut game);
        main_phase(&mut game, 2);
        impose(&mut game, Modifier::AttackTaxMana { mana: 1 });
        pass_until(&mut game, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        let bear = permanent(&game, D, GRIZZLY_BEARS);
        assert!(
            matches!(game.pending(), Pending::ChooseAttackers { player: B, attackers, .. }
            if attackers.contains(&bear))
        );
        observations.push(game.attack_mana_reach(D));
        game.apply(
            B,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bear, Defender::Player(A))],
            },
        )
        .unwrap();
        assert_eq!(game.payment_window().unwrap().0, D);
        game.apply(D, PlayerAction::PassPriority).unwrap();
        assert!(game.state.combat.attackers().is_empty());
    }
    assert_eq!(observations[0], observations[1]);
}

#[test]
fn three_payers_share_neither_costs_nor_mana_and_declining_rolls_back() {
    for decline in [true, false] {
        let mut game = board();
        main_phase(&mut game, 2);
        game.state.players[1].life = 2;
        impose(&mut game, Modifier::AttackTaxMana { mana: 1 });
        impose(&mut game, Modifier::AttackTaxLife { life: 1 });
        pass_until(&mut game, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        let attackers =
            [B, C, D].map(|p| (permanent(&game, p, GRIZZLY_BEARS), Defender::Player(A)));
        let declare = PlayerAction::DeclareAttackers {
            attackers: attackers.to_vec(),
        };
        assert!(game.apply(D, declare.clone()).is_err());
        game.apply(B, declare).unwrap();
        for p in [B, C, D] {
            assert_eq!(game.payment_window().unwrap().0, p);
            assert!(game.state.combat.attackers().is_empty());
            let source = permanent(&game, p, FOREST);
            let pay = PlayerAction::PayWindow {
                steps: vec![PaymentStep::ActivateManaAbility { source }],
            };
            game.apply(
                p,
                if p == D && decline {
                    PlayerAction::PassPriority
                } else {
                    pay
                },
            )
            .unwrap();
        }
        assert_eq!(
            game.state.combat.attackers().len(),
            if decline { 0 } else { 3 }
        );
        for p in [B, C, D] {
            let land = permanent(&game, p, FOREST);
            assert_eq!(
                game.state()
                    .object(land)
                    .unwrap()
                    .status
                    .contains(Status::TAPPED),
                !decline
            );
            let player = &game.state.players[usize::from(p.get())];
            assert_eq!(player.mana_pool.total(), 0);
            assert_eq!(
                player.life,
                (if p == B { 2 } else { 20 }) - i32::from(!decline)
            );
        }
    }
}
