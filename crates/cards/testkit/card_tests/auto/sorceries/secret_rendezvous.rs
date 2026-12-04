//! Secret Rendezvous instructs both players to draw in turn order.

use super::*;
use baylee_core::generated::index;

#[test]
fn secret_rendezvous_resolves_each_players_draws_in_turn_order() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let rendezvous = card_index("34b90d3e-f48c-41ff-b3e4-5cab7a9cd597");
    for (active, other) in [(caster, opponent), (opponent, caster)] {
        let mut engine = Duel::new(SEED, forest())
            .battlefield(
                0,
                &[index::LEYLINE_OF_ANTICIPATION, plains(), plains(), plains()],
            )
            .hand(0, &[rendezvous])
            .start();
        keep_mulligans(&mut engine);
        reach_their_main_phase(&mut engine, active);
        pass_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == caster),
        );
        assert_eq!(engine.state().turn.active, active);

        cast_from_hand(&mut engine, caster, rendezvous);
        let Pending::ChooseTargets {
            player,
            options,
            player_options,
            min,
            max,
            ..
        } = engine.pending()
        else {
            panic!("expected a target opponent");
        };
        assert_eq!((*player, *min, *max), (caster, 1, 1));
        assert!(options.is_empty());
        assert_eq!(player_options.as_slice(), [opponent]);
        let first = engine.state().journal.entries().len();
        engine
            .apply(
                caster,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![opponent],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);

        let drawers: Vec<_> = engine.state().journal.entries()[first..]
            .iter()
            .filter_map(|entry| match entry.event {
                GameEvent::CardsDrawn { player, count, .. } => {
                    Some(std::iter::repeat_n(player, usize::from(count)))
                }
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(drawers, [active, active, active, other, other, other]);
    }
}
