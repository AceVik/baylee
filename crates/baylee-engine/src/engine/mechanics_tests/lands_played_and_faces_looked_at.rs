//! "Whenever you play a land from exile" (*Prosper, Tome-Bound*), told by
//! where the land was, and "you may look at face-down creatures you don't
//! control any time" (*Keeper of the Lens*, CR 708.5), told only to the
//! player whose effect it is.

use super::*;
use crate::looks::face_down_shown_to;
use crate::object::Status;
use baylee_cards_dsl::effect::Duration;
use baylee_cards_dsl::filter::ZoneRef;
use baylee_cards_dsl::{
    Filter, Modifier, PlayerRel, TargetReq, TargetSpec, static_ability, triggered,
};

const FROM_EXILE: u32 = 7671;
const NOT_FROM_HAND: u32 = 7672;
const LEGENDS: u32 = 7673;
const ACRE: u32 = 7674;
const CROWN_LAND: u32 = 7675;
const LENS: u32 = 7676;
const TELLER: u32 = 7677;
const SHELL: u32 = 7678;

const fn gains(n: u32) -> Effect {
    Effect::GainLife {
        amount: baylee_cards_dsl::Amount::Fixed(n),
    }
}

static LEGENDARY: Filter = Filter::And(&[
    Filter::LAND,
    Filter::HasSupertype(baylee_core::types::SupertypeSet::LEGENDARY),
]);
static FACE_DOWN_FOE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::FaceDown,
    Filter::ControlledByOpponent,
]);
static FACE_DOWN: Filter = Filter::And(&[Filter::CREATURE, Filter::FaceDown]);

static FROM_EXILE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::PlaysLandFrom {
        who: PlayerRel::You,
        from: &[ZoneRef::Exile],
        filter: &Filter::LAND,
    },
    &[gains(1)]
)];
static NOT_FROM_HAND_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::PlaysLandFrom {
        who: PlayerRel::EachPlayer,
        from: &[ZoneRef::Exile, ZoneRef::Graveyard, ZoneRef::Library],
        filter: &Filter::LAND,
    },
    &[gains(10)]
)];
static LEGENDS_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::PlaysLandFrom {
        who: PlayerRel::You,
        from: &[],
        filter: &LEGENDARY,
    },
    &[gains(100)]
)];
static LENS_ABILITIES: &[AbilityDef] =
    &[static_ability!(FACE_DOWN_FOE, Modifier::MayLookAtFaceDown)];
static TELLER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AddTempModifier {
        target: TargetSpec::Object(&FACE_DOWN),
        modifier: Modifier::MayLookAtFaceDown,
        duration: Duration::Indefinitely,
    }],
    Some(TargetReq::one(TargetSpec::Object(&FACE_DOWN))),
)];

fn table(mine: &[u32], theirs: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let crown = FaceDef {
        supertypes: baylee_core::types::SupertypeSet::LEGENDARY,
        ..face("Crown Land", "{0}", TypeSet::LAND)
    };
    let mut engine = bench_now(
        7_671,
        vec![
            artifact(FROM_EXILE, "From Exile", FROM_EXILE_ABILITIES),
            artifact(NOT_FROM_HAND, "Not From Hand", NOT_FROM_HAND_ABILITIES),
            artifact(LEGENDS, "Legends", LEGENDS_ABILITIES),
            card(
                ACRE,
                face("Acre", "{0}", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
            card(CROWN_LAND, crown, KeywordSet::EMPTY, &[]),
            artifact(LENS, "Lens", LENS_ABILITIES),
            artifact(TELLER, "Teller", TELLER_ABILITIES),
            card(
                SHELL,
                creature_face("Shell", "{2}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(mine).holding(&[ACRE, CROWN_LAND]),
            Seat::with(theirs),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Plays `land` out of `from`, and says how much life that was worth.
fn worth(land: u32, from: ZoneLocation) -> i32 {
    let mut engine = table(&[FROM_EXILE, NOT_FROM_HAND, LEGENDS], &[]);
    let id = the(&engine, ZoneLocation::Hand(me()), land);
    if from != ZoneLocation::Hand(me()) {
        let state = &mut engine.state;
        state
            .move_object(id, from, ZonePosition::Top, Cause::DevCommand)
            .expect("there");
        let rider = crate::object::Rider::PlayableFromExileFor(me());
        state.object_mut(id).expect("there").riders.push(rider);
        engine.refresh_offer();
    }
    let before = life(&engine, me());
    engine
        .apply(me(), PlayerAction::PlayLand { card: id })
        .expect("a land drop");
    settle(&mut engine, me());
    life(&engine, me()) - before
}

#[test]
fn a_land_is_told_by_where_it_was_played_from_and_by_what_it_is() {
    let (hand, exile) = (ZoneLocation::Hand(me()), ZoneLocation::Exile(me()));
    assert_eq!(worth(ACRE, hand), 0);
    assert_eq!(worth(CROWN_LAND, hand), 100);
    assert_eq!(worth(ACRE, exile), 11);
    assert_eq!(worth(CROWN_LAND, exile), 111);
}

/// Turns the only `SHELL` face down, and says who is shown what it is.
fn turned_down(engine: &mut Bench) -> ObjectId {
    let shell = the(engine, ZoneLocation::Battlefield, SHELL);
    engine
        .state
        .object_mut(shell)
        .expect("there")
        .status
        .insert(Status::FACE_DOWN);
    shell
}

fn shown(engine: &Bench, id: ObjectId) -> [bool; 2] {
    let object = engine.state().object(id).expect("there");
    [me(), them()].map(|seat| face_down_shown_to(engine.state(), object, seat))
}

#[test]
fn a_lens_shows_its_controller_the_creatures_of_others() {
    let mut engine = table(&[LENS], &[SHELL]);
    let shell = turned_down(&mut engine);
    assert_eq!(shown(&engine, shell), [true, false]);
    let mut engine = table(&[LENS, SHELL], &[]);
    let shell = turned_down(&mut engine);
    assert_eq!(
        shown(&engine, shell),
        [false, false],
        "mine is not another's"
    );
    let mut engine = table(&[], &[LENS, SHELL]);
    let shell = turned_down(&mut engine);
    assert_eq!(shown(&engine, shell), [false, false]);
}

#[test]
fn a_creature_looked_at_once_stays_known_to_who_looked() {
    let mut engine = table(&[TELLER], &[SHELL]);
    let shell = turned_down(&mut engine);
    engine.refresh_offer();
    assert_eq!(shown(&engine, shell), [false, false]);
    let teller = the(&engine, ZoneLocation::Battlefield, TELLER);
    activate(&mut engine, me(), teller, 0);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![shell],
                    players: vec![],
                },
            )
            .expect("a legal target");
    }
    settle(&mut engine, me());
    assert_eq!(shown(&engine, shell), [true, false]);
    // The effect is the resolved ability's: the teller may go.
    engine
        .state
        .move_object(
            teller,
            ZoneLocation::Graveyard(me()),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .expect("gone");
    assert_eq!(shown(&engine, shell), [true, false]);
}
