//! `Modifier::RevealsFirstDrawOnOwnTurns` and `Modifier::RevealsFirstDrawEachTurn`
//! with `Trigger::DrawRevealed`, which reveal a drawn card (CR 701.20a).
//!
//! And a card found into face-down exile (`Find::EXILE_FACE_DOWN`,
//! CR 406.3) with a free cast capped by the spell's mana value
//! (`PlayCostMode::WithoutPayingIfManaValueAtMost`).
use super::*;
use crate::object::Status;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::prelude::{Find, Trigger, static_ability, triggered};
use baylee_cards_dsl::{Filter, Modifier, PlayCostMode, PlayCount, PlaySource, PlayerRel, ZoneRef};

const REVEALER: u32 = 7960;
const FINDER: u32 = 7961;
const CHEAP: u32 = 7962;
const DEAR: u32 = 7963;
const EACH_TURN: u32 = 7964;

static REVEALS: &[AbilityDef] = &[
    static_ability!(Filter::This, Modifier::RevealsFirstDrawOnOwnTurns),
    triggered!(
        Trigger::DrawRevealed(&Filter::LAND),
        &[Effect::gain_life(1)]
    ),
    triggered!(
        Trigger::DrawRevealed(&Filter::NONLAND),
        &[Effect::gain_life(100)]
    ),
];
static REVEALS_EACH_TURN: &[AbilityDef] = &[
    static_ability!(Filter::This, Modifier::RevealsFirstDrawEachTurn),
    triggered!(
        Trigger::DrawRevealed(&Filter::LAND),
        &[Effect::gain_life(1)]
    ),
];
static FINDS: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[
        Effect::SearchLibrary {
            filter: &Filter::Any,
            finds: &[Find::EXILE_FACE_DOWN],
            optional: false
        },
        Effect::Play {
            source: PlaySource::LinkedExile,
            filter: &Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingIfManaValueAtMost(2),
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: false,
            optional: true
        },
        Effect::ReturnLinkedExile { to: ZoneRef::Hand }
    ]
)];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    vec![
        make(REVEALER, "Open hand", "{0}", TypeSet::ENCHANTMENT, REVEALS),
        make(
            EACH_TURN,
            "Open book",
            "{0}",
            TypeSet::ENCHANTMENT,
            REVEALS_EACH_TURN,
        ),
        make(FINDER, "Sealed wish", "{0}", TypeSet::ARTIFACT, FINDS),
        make(CHEAP, "Cheap relic", "{2}", TypeSet::ARTIFACT, &[]),
        make(DEAR, "Dear relic", "{3}", TypeSet::ARTIFACT, &[]),
    ]
}

/// Each source reveals the turn's first card and triggers on its own reveal,
/// once; later cards, and every draw on another player's turn, stay hidden.
#[test]
fn the_first_card_drawn_on_your_own_turn_is_revealed_by_each_source() {
    let mut e = bench_now(
        7960,
        cards(),
        [Seat::with(&[REVEALER, REVEALER]), Seat::default()],
    );
    to_main(&mut e, me());
    e.state.draw_cards(them(), 1);
    assert_eq!(e.state().players[0].life, 20, "not your draw");
    e.state.draw_cards(me(), 2);
    e.state.draw_cards(me(), 1);
    let shown: Vec<_> = e
        .state()
        .journal
        .entries()
        .iter()
        .filter(|entry| matches!(entry.event, crate::event::GameEvent::DrawRevealed { .. }))
        .collect();
    assert_eq!(shown.len(), 2, "one reveal by each source");
    e.apply(me(), PlayerAction::PassPriority).unwrap();
    walk_until(&mut e, |e| {
        e.state().zones.list(ZoneLocation::Stack).is_empty()
    });
    assert_eq!(e.state().players[0].life, 22, "a land, seen by each once");

    to_main(&mut e, them());
    e.state.draw_cards(me(), 1);
    e.apply(them(), PlayerAction::PassPriority).unwrap();
    walk_until(&mut e, |e| {
        e.state().zones.list(ZoneLocation::Stack).is_empty()
    });
    assert_eq!(e.state().players[0].life, 22, "not your turn");
}

/// "Reveal the first card you draw each turn": the turn's first draw on either
/// player's turn, once each, and never an opponent's card.
#[test]
fn the_first_card_drawn_each_turn_is_revealed_on_either_players_turn() {
    let mut e = bench_now(7964, cards(), [Seat::with(&[EACH_TURN]), Seat::default()]);
    let mut life = 20;
    for active in [me(), them()] {
        to_main(&mut e, active);
        e.state.draw_cards(them(), 2);
        e.state.draw_cards(me(), 1);
        e.state.draw_cards(me(), 1);
        e.apply(active, PlayerAction::PassPriority).unwrap();
        walk_until(&mut e, |e| {
            e.state().zones.list(ZoneLocation::Stack).is_empty()
        });
        life += 1;
        assert_eq!(e.state().players[0].life, life, "once on {active:?}'s turn");
    }
}

/// The found card is face down in exile, seen by its finder alone. A spell
/// within the cap is offered for nothing, one above it is not, and a card
/// left uncast goes to the hand face up.
#[test]
fn a_card_found_face_down_is_cast_free_only_within_the_mana_value() {
    for (wanted, offered) in [(CHEAP, true), (DEAR, false)] {
        let mut e = bench_now(
            7961,
            cards(),
            [Seat::default().holding(&[FINDER, wanted]), Seat::default()],
        );
        to_main(&mut e, me());
        let in_hand = |e: &Bench, index: u32| {
            e.state()
                .zones
                .list(ZoneLocation::Hand(me()))
                .iter()
                .copied()
                .find(|&id| {
                    e.state()
                        .object(id)
                        .and_then(|o| o.card)
                        .is_some_and(|c| c.index == CardIndex::new(index))
                })
                .expect("the card is in hand")
        };
        let found = in_hand(&e, wanted);
        e.state
            .move_object(
                found,
                ZoneLocation::Library(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        let finder = in_hand(&e, FINDER);
        e.apply(me(), PlayerAction::CastSpell { card: finder })
            .unwrap();
        let choosing = |e: &Bench| matches!(e.pending(), Pending::ChooseCards { .. });
        while !choosing(&e) {
            let Pending::Priority { player, .. } = *e.pending() else {
                panic!("unexpected {:?}", e.pending());
            };
            e.apply(player, PlayerAction::PassPriority).unwrap();
        }
        let choose = PlayerAction::ChooseObjects {
            objects: vec![found],
        };
        e.apply(me(), choose.clone()).unwrap();
        assert_eq!(choosing(&e), offered, "{:?}", e.pending());
        if offered {
            let hidden = e.state().object(found).unwrap();
            assert_eq!(hidden.zone, Zone::Exile);
            assert!(hidden.status.contains(Status::FACE_DOWN));
            assert!(hidden.riders.iter().any(|rider| matches!(
                rider,
                crate::object::Rider::ExileVisibility { seen, .. }
                    if seen.contains(me()) && !seen.contains(them())
            )));
            e.apply(me(), choose).unwrap();
            assert_eq!(e.state().object(found).unwrap().zone, Zone::Stack);
        } else {
            let returned = e.state().object(found).unwrap();
            assert_eq!(returned.zone, Zone::Hand);
            assert!(!returned.status.contains(Status::FACE_DOWN));
        }
    }
}
