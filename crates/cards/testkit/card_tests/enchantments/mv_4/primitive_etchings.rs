//! `enchantments/mv_4/primitive_etchings.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn primitive_etchings() -> CardIndex {
    card_index("dddda9a2-dc59-446d-bfc4-3240d12a3654")
}

/// "Reveal the first card you draw each turn. Whenever you reveal a creature
/// card this way, draw a card.": the first card of a turn alone, on either
/// player's turn.
#[test]
fn primitive_etchings_draws_for_a_creature_card_drawn_first() {
    for (top, active, draws) in [
        (index::GRIZZLY_BEARS, P0, 1),
        (index::GRIZZLY_BEARS, P1, 1),
        (index::ISLAND, P0, 0),
    ] {
        let mut e = lk::game_now(
            SEED,
            &[primitive_etchings()],
            &[],
            &[
                index::ANCESTRAL_RECALL,
                index::ANCESTRAL_RECALL,
                index::HILL_GIANT,
                top,
            ],
            &[],
        );
        // The Giant is the second card of the turn and shows nothing.
        lk::put_on_top(&mut e, P0, index::HILL_GIANT);
        lk::put_on_top(&mut e, P0, top);
        pass_until(&mut e, |e| {
            e.state().turn.active == active
                && e.state().turn.phase == Phase::FirstMain
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
        });
        for bonus in [draws, 0] {
            pass_until(
                &mut e,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
            );
            let before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
            lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
            cast_with_floating(&mut e, P0, index::ANCESTRAL_RECALL);
            lk::aim_player(&mut e, P0);
            lk::settle(&mut e);
            assert_eq!(
                e.state().zones.list(ZoneLocation::Hand(P0)).len(),
                before - 1 + 3 + bonus,
                "{top:?} on {active:?}'s turn"
            );
        }
    }
}

/// `COMPAT(rules_revision 5)`: below it the card was a stub that reveals and
/// draws nothing, as every conversion of an older record reads it.
#[test]
fn primitive_etchings_below_revision_5_does_nothing() {
    for revision in [0, 4] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[primitive_etchings()],
            &[],
            &[index::ANCESTRAL_RECALL, index::GRIZZLY_BEARS],
            &[],
        );
        lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        let before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, index::ANCESTRAL_RECALL);
        lk::aim_player(&mut e, P0);
        lk::settle(&mut e);
        assert_eq!(
            e.state().zones.list(ZoneLocation::Hand(P0)).len(),
            before - 1 + 3
        );
        assert!(!e.state().journal.entries().iter().any(|entry| matches!(
            entry.event,
            baylee_engine::event::GameEvent::Revealed { .. }
        )));
    }
}
