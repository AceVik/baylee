//! A hand put on the bottom of its owner's library "in any order" by another
//! player's permanent (CR 401.4): the owner orders the cards, and nobody else
//! sees them.

use super::*;
use baylee_cards_dsl::{Amount, ChooseMove, ChooseZone, Filter, PlayerRel, Trigger, triggered};

const BOX: u32 = 99_790;
const BEAR: u32 = 99_791;
const RELIC: u32 = 99_792;

static CYCLES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: baylee_cards_dsl::StepKind::Draw,
        whose: PlayerRel::EachPlayer
    },
    &[Effect::ChooseCardEx {
        chooser: PlayerRel::ActivePlayer,
        zone: ChooseZone::Hand(PlayerRel::ActivePlayer),
        filter: &Filter::Any,
        min: 0,
        max: Amount::Fixed(0),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder,
        then: &[],
        for_unchosen: &[],
    }]
)];

#[test]
fn the_owner_of_the_hand_orders_it_and_the_controller_sees_nothing() {
    let cards = vec![
        card(
            BOX,
            face("Box", "{4}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            CYCLES,
        ),
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            RELIC,
            face("Relic", "{1}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(
        790,
        cards,
        [Seat::with(&[BOX]), Seat::default().holding(&[BEAR, RELIC])],
    );
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    assert_eq!(engine.state().turn.active, them());
    let Pending::Arrange { player, cards, .. } = engine.pending().clone() else {
        unreachable!("walked to it")
    };
    assert_eq!(player, them(), "CR 401.4: the owner orders the cards");
    let hand = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(them()))
        .clone();
    assert_eq!((cards.len(), hand.len()), (3, 3), "the drawn card as well");
    assert!(engine.information_pending_for(me()).is_none());
    assert_eq!(engine.held_choices(), vec![]);
    let bear = the(&engine, ZoneLocation::Hand(them()), BEAR);
    let mut order: Vec<_> = cards.iter().copied().filter(|&c| c != bear).collect();
    order.push(bear);
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::Arrange {
                    piles: vec![order.clone()]
                }
            )
            .is_err()
    );
    engine
        .apply(them(), PlayerAction::Arrange { piles: vec![order] })
        .expect("the owner's order");
    let library = engine.state().zones.list(ZoneLocation::Library(them()));
    assert_eq!(library[0], bear, "the last card is the bottom one");
}
