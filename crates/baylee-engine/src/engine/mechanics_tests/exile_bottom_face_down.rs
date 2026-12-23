//! `Effect::ExileBottomFaceDown` against made-up cards: "exile the bottom
//! card of each opponent's library face down. For as long as those cards
//! remain exiled, you may look at them, you may cast permanent spells from
//! among them, and you may spend mana as though it were mana of any color to
//! cast those spells."

use super::*;
use crate::object::{Rider, Status};
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{ExilePermission, PlayWindow, PlayerRel};

/// "{0}: Exile the bottom card of each opponent's library face down. ..."
const FLAIL: u32 = 99_815;
/// A creature and a sorcery for blue mana, which nobody here has.
const SWIMMER: u32 = 99_816;
const TIDE: u32 = 99_817;

static FLAILS: &[AbilityDef] = &[free(
    &[Effect::ExileBottomFaceDown {
        who: PlayerRel::EachOpponent,
        permission: ExilePermission::cast(PlayWindow::WhileExiled)
            .with_spell_types(TypeSet::CREATURE.union(TypeSet::ARTIFACT))
            .spend_mana_as_any_color(),
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(FLAIL, face("Flail", "{0}", TypeSet::ARTIFACT), none, FLAILS),
        card(SWIMMER, creature_face("Swimmer", "{U}", 1, 1), none, &[]),
        card(TIDE, face("Tide", "{U}", TypeSet::SORCERY), none, &[]),
    ]
}

/// Seat 0 has a Forest and the Flail, `bottom` lies at the bottom of seat
/// 1's library, and the Flail has been used. Returns the exiled card.
fn flailed(bottom: u32) -> (Bench, ObjectId) {
    let seats = [
        Seat::with(&[FLAIL, forest()]),
        Seat::default().holding(&[bottom]),
    ];
    let mut engine = bench(0xF1A, cards(), seats);
    to_main(&mut engine, me());
    let bottom = the(&engine, ZoneLocation::Hand(them()), bottom);
    engine
        .state
        .move_object(
            bottom,
            ZoneLocation::Library(them()),
            ZonePosition::Bottom,
            crate::event::Cause::Setup,
        )
        .unwrap();
    let mine = engine.state().zones.list(ZoneLocation::Library(me())).len();
    let flail = the(&engine, ZoneLocation::Battlefield, FLAIL);
    activate(&mut engine, me(), flail, 0);
    settle(&mut engine, me());
    let state = engine.state();
    assert_eq!(state.object(bottom).unwrap().zone, Zone::Exile);
    assert_eq!(
        state.zones.list(ZoneLocation::Library(me())).len(),
        mine,
        "an opponent's library and not one's own"
    );
    (engine, bottom)
}

fn castable(engine: &Bench, id: ObjectId) -> bool {
    let (player, legal) = offer(engine);
    player == me() && legal.castable.contains(&id)
}

/// Face down, and nobody but the player of the ability may look: not even
/// the card's owner.
#[test]
fn only_the_player_of_the_ability_may_look() {
    let (engine, exiled) = flailed(SWIMMER);
    let hidden = engine.state().object(exiled).unwrap();
    assert!(hidden.status.contains(Status::FACE_DOWN));
    assert!(hidden.may_look_at_exile(me()));
    assert!(!hidden.may_look_at_exile(them()));
    let looks = |rider: &Rider| matches!(rider, Rider::ExileVisibility { follow_source, .. } if !follow_source);
    assert!(hidden.riders.iter().any(looks));
}

/// The creature is cast for mana of another colour, also once the Flail is
/// gone, and it enters under the caster's control.
#[test]
fn a_permanent_spell_is_cast_with_any_colour_also_after_the_source_left() {
    let (mut engine, exiled) = flailed(SWIMMER);
    let flail = the(&engine, ZoneLocation::Battlefield, FLAIL);
    engine
        .state
        .move_object(
            flail,
            ZoneLocation::Graveyard(me()),
            ZonePosition::Top,
            crate::event::Cause::Setup,
        )
        .unwrap();
    float_all(&mut engine, me());
    assert!(castable(&engine, exiled));
    engine
        .apply(me(), PlayerAction::CastSpell { card: exiled })
        .unwrap();
    settle(&mut engine, me());
    let cast = engine.state().object(exiled).unwrap();
    assert_eq!((cast.zone, cast.controller), (Zone::Battlefield, me()));
    assert_eq!(cast.owner, them());
    assert!(!cast.status.contains(Status::FACE_DOWN));
}

/// What is no permanent spell may be looked at and not cast.
#[test]
fn a_sorcery_is_not_offered() {
    let (mut engine, exiled) = flailed(TIDE);
    float_all(&mut engine, me());
    assert!(!castable(&engine, exiled));
    let hidden = engine.state().object(exiled).unwrap();
    assert!(hidden.may_look_at_exile(me()));
}
