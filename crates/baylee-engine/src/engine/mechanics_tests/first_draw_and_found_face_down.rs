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
use baylee_cards_dsl::{
    ExilePermission, Filter, Modifier, PlayCostMode, PlayCount, PlaySource, PlayWindow, PlayerRel,
    ZoneRef,
};

const REVEALER: u32 = 7960;
const FINDER: u32 = 7961;
const CHEAP: u32 = 7962;
const DEAR: u32 = 7963;
const EACH_TURN: u32 = 7964;
const KEEPER: u32 = 7965;
const FREE: u32 = 7966;
const LAND: u32 = 7967;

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

static KEEPS: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[
        Effect::SearchLibrary {
            filter: &Filter::Any,
            finds: &[Find::EXILE_FACE_DOWN],
            optional: false
        },
        Effect::GrantLinkedExilePermission {
            permission: ExilePermission::play(PlayWindow::WhileExiled)
        }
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
        make(KEEPER, "Kept wish", "{0}", TypeSet::ARTIFACT, KEEPS),
        make(FREE, "Free relic", "{0}", TypeSet::ARTIFACT, &[]),
        super::super::synthetic::land(LAND, "Buried field", &[]),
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

/// `me` casts `finder` with `wanted` on top of their library and finds it;
/// returns the card, with the game at the next question.
fn find_with(finder: u32, wanted: u32) -> (Bench, ObjectId) {
    let mut e = bench_now(
        7961,
        cards(),
        [Seat::default().holding(&[finder, wanted]), Seat::default()],
    );
    to_main(&mut e, me());
    let found = the(&e, ZoneLocation::Hand(me()), wanted);
    e.state
        .move_object(
            found,
            ZoneLocation::Library(me()),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    let finder = the(&e, ZoneLocation::Hand(me()), finder);
    e.apply(me(), PlayerAction::CastSpell { card: finder })
        .unwrap();
    while !choosing(&e) {
        let Pending::Priority { player, .. } = *e.pending() else {
            panic!("unexpected {:?}", e.pending());
        };
        e.apply(player, PlayerAction::PassPriority).unwrap();
    }
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    (e, found)
}

fn choosing(e: &Bench) -> bool {
    matches!(e.pending(), Pending::ChooseCards { .. })
}

/// Face down in exile, known to its finder alone (CR 406.3).
#[track_caller]
fn assert_hidden(e: &Bench, found: ObjectId) {
    let hidden = e.state().object(found).unwrap();
    assert_eq!(hidden.zone, Zone::Exile);
    assert!(hidden.status.contains(Status::FACE_DOWN));
    assert!(hidden.riders.iter().any(|rider| matches!(
        rider,
        crate::object::Rider::ExileVisibility { seen, .. }
            if seen.contains(me()) && !seen.contains(them())
    )));
}

/// The found card is face down in exile, seen by its finder alone. A spell
/// within the cap is offered for nothing, one above it is not, and a card
/// left uncast goes to the hand face up.
#[test]
fn a_card_found_face_down_is_cast_free_only_within_the_mana_value() {
    for (wanted, offered) in [(CHEAP, true), (DEAR, false)] {
        let (mut e, found) = find_with(FINDER, wanted);
        assert_eq!(choosing(&e), offered, "{:?}", e.pending());
        if offered {
            assert_hidden(&e, found);
            e.apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![found],
                },
            )
            .unwrap();
            assert_eq!(e.state().object(found).unwrap().zone, Zone::Stack);
        } else {
            let returned = e.state().object(found).unwrap();
            assert_eq!(returned.zone, Zone::Hand);
            assert!(!returned.status.contains(Status::FACE_DOWN));
        }
    }
}

/// "For as long as that card remains exiled, you may play it": the linked
/// permission reaches the card its own ability exiled face down, for its
/// finder alone, and the card is turned up as it is cast.
#[test]
fn a_card_found_face_down_stays_playable_while_it_is_exiled() {
    let (mut e, found) = find_with(KEEPER, FREE);
    settle(&mut e, me());
    assert_hidden(&e, found);
    let may_play = |e: &Bench, player| {
        e.state()
            .play_permissions
            .iter()
            .any(|p| p.card == found && p.player == player)
    };
    assert!(may_play(&e, me()) && !may_play(&e, them()));
    to_main(&mut e, them());
    to_main(&mut e, me());
    assert_hidden(&e, found);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    assert!(legal.castable.contains(&found));
    e.apply(me(), PlayerAction::CastSpell { card: found })
        .unwrap();
    settle(&mut e, me());
    let played = e.state().object(found).unwrap();
    assert_eq!(played.zone, Zone::Battlefield);
    assert!(!played.status.contains(Status::FACE_DOWN));
}

/// A land found that way is played like any land: offered while its owner has
/// a land play left, turned up as it enters.
#[test]
fn a_land_found_face_down_is_played_from_exile() {
    let (mut e, found) = find_with(KEEPER, LAND);
    settle(&mut e, me());
    assert_hidden(&e, found);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    assert!(legal.lands.contains(&found));
    e.apply(me(), PlayerAction::PlayLand { card: found })
        .unwrap();
    let played = e.state().object(found).unwrap();
    assert_eq!(played.zone, Zone::Battlefield);
    assert!(!played.status.contains(Status::FACE_DOWN));
    assert!(played.characteristics().types.contains(TypeSet::LAND));
    assert_eq!(e.state().players[0].lands_played_this_turn, 1);
}
