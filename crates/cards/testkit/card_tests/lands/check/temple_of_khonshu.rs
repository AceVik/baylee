//! Temple of Khonshu: untapped beside a Dimension.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::{Duration, Layer, Modifier};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;
use baylee_core::ids::EffectId;
use baylee_engine::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use kit::{P0, P1};

const TEMPLE: CardIndex = index::TEMPLE_OF_KHONSHU;
const VIRTUE: CardIndex = index::INTANGIBLE_VIRTUE;

/// "This land enters tapped unless you control a Dimension." No card is one
/// yet, so an enchantment is given the type here; the opponent's is not mine.
#[test]
fn it_waits_for_a_dimension() {
    for dimension in [None, Some(P1), Some(P0)] {
        let mut e = kit::game_now(SEED, &[VIRTUE], &[VIRTUE], &[TEMPLE], &[]);
        if let Some(seat) = dimension {
            let virtue = kit::obj(&e, seat, VIRTUE);
            let state = e.dev_state_mut(seat).unwrap();
            let timestamp = state.next_timestamp();
            let filter = EffectFilter::object(state, virtue);
            state.effects.register(ContinuousEffect {
                id: EffectId::new(0),
                source: None,
                controller: seat,
                origin: EffectOrigin::Resolution,
                layer: Layer::Type,
                timestamp,
                duration: Duration::UntilEndOfTurn,
                filter,
                modifier: Modifier::AddSubtype(subtypes::enchantment::DIMENSION),
            });
            e.refresh_offer();
        }
        let temple = play_land(&mut e, P0, TEMPLE);
        assert_eq!(entered_tapped(&e, temple), dimension != Some(P0));
    }
}

/// "{T}: Add {W} or {B}."
#[test]
fn it_makes_white_or_black() {
    for color in [ManaColor::White, ManaColor::Black] {
        let mut e = kit::game_now(SEED, &[TEMPLE], &[], &[], &[]);
        activate(&mut e, P0, TEMPLE, 0);
        let Pending::ChooseColor { player, options } = e.pending().clone() else {
            panic!("a color was to be named, got {:?}", e.pending());
        };
        assert_eq!((player, options.len()), (P0, 2));
        e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
        assert_eq!(kit::pool_of(&e, P0, color), 1);
        assert_eq!(kit::pool_total(&e, P0), 1);
    }
}
