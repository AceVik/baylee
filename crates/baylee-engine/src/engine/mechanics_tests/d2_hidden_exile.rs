//! Cards exiled face down with a permanent: who may look at them, who may
//! play them, what brings them back and in which order they go on top of a
//! library (`Effect::ExileFaceDown`, `MoveLinkedExile`,
//! `PutOnTopInAnyOrder`), against made-up cards.
use super::*;
use baylee_cards_dsl::{
    AltCastPrice, AltCastZones, Amount, DefinedObjects, Filter, HiddenCards, HiddenSight, Layer,
    Modifier, PlayerRel, ZoneRef,
};

const VAULT: u32 = 99_521;
const THEIRS: u32 = 99_522;
const TRINKET: u32 = 99_523;
const RACK: u32 = 99_524;

const fn top(library: PlayerRel, seen_by: HiddenSight) -> Effect {
    Effect::ExileFaceDown {
        cards: HiddenCards::Top {
            library,
            count: Amount::Fixed(1),
        },
        seen_by,
    }
}

/// 0: everybody's top card, seen by whoever controls this; 1: the same, seen
/// by nobody; 2: what its controller owns comes back; and what it exiled is
/// theirs to play.
static VAULTS: &[AbilityDef] = &[
    free(
        &[top(PlayerRel::EachPlayer, HiddenSight::ControllerOfThis)],
        None,
    ),
    free(&[top(PlayerRel::EachPlayer, HiddenSight::Nobody)], None),
    free(
        &[Effect::MoveLinkedExile {
            filter: &Filter::OwnedByYou,
            to: ZoneRef::Hand,
        }],
        None,
    ),
    baylee_cards_dsl::static_ability!(
        Filter::Any,
        Modifier::MayCastWithAltCost {
            who: PlayerRel::You,
            zones: AltCastZones::LinkedExile,
            grant_zone_permission: true,
            allow_lands: true,
            with_flash: false,
            max_mana_value: None,
            once_per_turn: false,
            price: AltCastPrice::Normal,
        }
    ),
];

static RACKS: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::ExileFaceDown {
            cards: HiddenCards::Hand(PlayerRel::You),
            seen_by: HiddenSight::You,
        }],
        then: &[Effect::PutOnTopInAnyOrder {
            cards: DefinedObjects::Remembered,
        }],
    }],
    None,
)];

fn vaults(seed: u64, seats: [Seat; 2]) -> Bench {
    let artifact = |index, name, abilities| {
        let face = face(name, "{0}", TypeSet::ARTIFACT);
        card(index, face, KeywordSet::EMPTY, abilities)
    };
    let cards = vec![
        artifact(VAULT, "Vault", VAULTS),
        artifact(THEIRS, "Theirs", &[]),
        artifact(TRINKET, "Trinket", &[]),
        artifact(RACK, "Rack", RACKS),
    ];
    let mut engine = bench_now(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

/// A card of `seat`'s hand goes on top of their library.
fn on_top(engine: &mut Bench, seat: PlayerId, index: u32) -> ObjectId {
    let id = the(engine, ZoneLocation::Hand(seat), index);
    engine
        .state
        .move_object(
            id,
            ZoneLocation::Library(seat),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Setup,
        )
        .expect("a card of the hand");
    id
}

fn sight(engine: &Bench, id: ObjectId) -> [bool; 2] {
    let object = engine.state().object(id).expect("the card");
    assert_eq!(object.zone, Zone::Exile);
    assert!(object.status.contains(crate::object::Status::FACE_DOWN));
    [me(), them()].map(|seat| object.may_look_at_exile(seat))
}

fn may_play(engine: &Bench, seat: PlayerId, id: ObjectId) -> bool {
    let (player, legal) = offer(engine);
    player == seat && legal.castable.contains(&id)
}

/// The Vault with one card of each player under it, exiled by ability `n`.
fn filled(seed: u64, n: u32) -> (Bench, ObjectId, [ObjectId; 2]) {
    let mut engine = vaults(
        seed,
        [
            Seat::with(&[VAULT]).holding(&[TRINKET]),
            Seat::default().holding(&[THEIRS]),
        ],
    );
    let vault = the(&engine, ZoneLocation::Battlefield, VAULT);
    let under = [
        on_top(&mut engine, me(), TRINKET),
        on_top(&mut engine, them(), THEIRS),
    ];
    activate(&mut engine, me(), vault, n);
    settle(&mut engine, me());
    (engine, vault, under)
}

/// "You may look at cards exiled with this and you may play them": the one
/// who controls the permanent, and nobody once it is gone (CR 406.3b, 406.6).
#[test]
fn its_controller_looks_and_plays_as_long_as_it_is_there() {
    let (mut engine, vault, [mine, theirs]) = filled(521, 0);
    for id in [mine, theirs] {
        assert_eq!(sight(&engine, id), [true, false]);
        assert!(may_play(&engine, me(), id));
    }
    engine
        .apply(me(), PlayerAction::CastSpell { card: theirs })
        .expect("another player's card");
    settle(&mut engine, me());
    let entered = engine.state().object(theirs).unwrap();
    assert_eq!(
        (entered.zone, entered.controller),
        (Zone::Battlefield, me())
    );
    move_to_graveyard(&mut engine, me(), vault);
    assert!(!may_play(&engine, me(), mine));
}

/// The one who takes the permanent over looks and plays from then on.
#[test]
fn a_new_controller_looks_and_plays() {
    let (mut engine, vault, [mine, _]) = filled(522, 0);
    let timestamp = engine.state.next_timestamp();
    engine
        .state
        .effects
        .register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: None,
            controller: them(),
            origin: crate::effects::EffectOrigin::Resolution,
            layer: Layer::Control,
            timestamp,
            duration: baylee_cards_dsl::Duration::Indefinitely,
            filter: crate::effects::EffectFilter::object(&engine.state, vault),
            modifier: Modifier::GainControl,
        });
    engine.state.refresh_characteristics();
    to_main(&mut engine, them());
    assert!(sight(&engine, mine)[1]);
    assert!(may_play(&engine, them(), mine));
}

/// What nobody may look at nobody may play either, although the permanent
/// says "you may play": the player would have to be shown it (CR 406.3b).
#[test]
fn what_nobody_may_see_is_not_offered() {
    let (engine, _, under) = filled(523, 1);
    for id in under {
        assert_eq!(sight(&engine, id), [false, false]);
        assert!(!may_play(&engine, me(), id));
    }
}

/// "Return all cards you own exiled with this": what the others own stays.
#[test]
fn only_the_cards_its_controller_owns_come_back() {
    let (mut engine, vault, [mine, theirs]) = filled(524, 1);
    activate(&mut engine, me(), vault, 2);
    settle(&mut engine, me());
    let zone = |id| engine.state().object(id).unwrap().zone;
    assert_eq!([zone(mine), zone(theirs)], [Zone::Hand, Zone::Exile]);
}

/// Back on top of the library in the order the player says, the first one on
/// top; and one card asks nothing.
#[test]
fn the_exiled_hand_goes_on_top_in_the_order_said() {
    for hand in [&[TRINKET, THEIRS][..], &[TRINKET][..]] {
        let mut engine = vaults(525, [Seat::with(&[RACK]).holding(hand), Seat::default()]);
        let rack = the(&engine, ZoneLocation::Battlefield, RACK);
        let held = engine.state().zones.list(ZoneLocation::Hand(me())).clone();
        activate(&mut engine, me(), rack, 0);
        let mut order: Vec<_> = held.iter().copied().collect();
        order.reverse();
        if order.len() > 1 {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::Arrange { .. })
            });
            let piles = vec![order.clone()];
            engine
                .apply(me(), PlayerAction::Arrange { piles })
                .expect("the exiled cards");
        }
        settle(&mut engine, me());
        let library = engine.state().zones.list(ZoneLocation::Library(me()));
        let on_top: Vec<_> = library.iter().rev().take(order.len()).copied().collect();
        assert_eq!(on_top, order);
        assert!(
            engine
                .state()
                .zones
                .list(ZoneLocation::Hand(me()))
                .is_empty()
        );
    }
}
