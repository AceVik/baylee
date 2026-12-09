//! Secret Rendezvous ({1}{W}{W} Sorcery): "You and target opponent each draw
//! three cards." One instruction makes both players draw, so the active
//! player draws first (CR 121.2c). Rules revision 0 played it as two
//! instructions, the caster's draws first; its records keep that.

use super::*;
use baylee_core::generated::index;
use baylee_core::preset::{HouseRules, RULES_REVISION};

/// Casts Secret Rendezvous (with Leyline of Anticipation, so also in the
/// opponent's turn) at `revision` while `active` has the turn, and returns
/// who drew each card, in order.
fn drawers(revision: u16, active: PlayerId) -> Vec<PlayerId> {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let rendezvous = card_index("34b90d3e-f48c-41ff-b3e4-5cab7a9cd597");
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[index::LEYLINE_OF_ANTICIPATION, plains(), plains(), plains()],
        )
        .hand(0, &[rendezvous])
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, active);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == caster),
    );
    assert_eq!(engine.state().turn.active, active);

    cast_from_hand(&mut engine, caster, rendezvous);
    // "Target opponent" names a seat and no object, so it is asked as a
    // player choice.
    let Pending::ChoosePlayer { player, options } = engine.pending() else {
        panic!("expected a target opponent, got {:?}", engine.pending());
    };
    assert_eq!(*player, caster);
    assert_eq!(options.as_slice(), [opponent]);
    let first = engine.state().journal.entries().len();
    engine
        .apply(caster, PlayerAction::ChoosePlayer(opponent))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    engine.state().journal.entries()[first..]
        .iter()
        .filter_map(|entry| match entry.event {
            GameEvent::CardsDrawn { player, count, .. } => {
                Some(std::iter::repeat_n(player, usize::from(count)))
            }
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn secret_rendezvous_resolves_each_players_draws_in_turn_order() {
    let (caster, opponent) = (PlayerId::new(0), PlayerId::new(1));
    for (active, other) in [(caster, opponent), (opponent, caster)] {
        assert_eq!(
            drawers(RULES_REVISION, active),
            [active, active, active, other, other, other],
            "the active player draws first"
        );
    }
}

/// `COMPAT(rules_revision 1)`: below it the caster drew first, also in the
/// opponent's turn, as every record from before the fix was played.
#[test]
fn secret_rendezvous_below_revision_1_draws_for_the_caster_first() {
    let (caster, opponent) = (PlayerId::new(0), PlayerId::new(1));
    for active in [caster, opponent] {
        assert_eq!(
            drawers(0, active),
            [caster, caster, caster, opponent, opponent, opponent]
        );
    }
}
