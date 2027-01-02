//! "Permanents of a player don't untap during the next untap step"
//! (`Effect::DontUntapNextUntapStep`): which ones, in whose step, and for how
//! long (CR 502.3, 611.2c).

use super::*;
use crate::object::Status;
use baylee_cards_dsl::{Duration, Effect, Filter, PlayerRel, TargetSpec, UntapHold, spell};

const BEAR: u32 = 9780;
const ROCK: u32 = 9781;
/// "{0} sorcery: Creatures target player controls don't untap …"
const HOLDS: [(u32, UntapHold); 3] = [
    (9782, UntapHold::AllInThatStep),
    (9783, UntapHold::ThoseInThatStep),
    (9784, UntapHold::ThoseInTheirStep),
];
/// "{0} sorcery: Gain control of target creature."
const THEFT: u32 = 9785;

static THEFT_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::GainControlEx {
        target: TargetSpec::Object(&Filter::CREATURE),
        to: PlayerRel::You,
        duration: Duration::Permanent,
        untap: false,
        haste_until_eot: false,
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];

fn holding(hold: UntapHold) -> &'static [AbilityDef] {
    let effects: &'static [Effect] = Box::leak(Box::new([Effect::DontUntapNextUntapStep {
        who: PlayerRel::Chosen,
        filter: &Filter::CREATURE,
        hold,
    }]));
    Box::leak(Box::new([spell!(
        effects,
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )]))
}

fn board(hand: &[u32]) -> Bench {
    let sorcery = |name| face(name, "{0}", TypeSet::SORCERY);
    let mut cards = vec![
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            ROCK,
            face("Rock", "{2}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(THEFT, sorcery("Theft"), KeywordSet::EMPTY, THEFT_ABILITIES),
    ];
    for (index, hold) in HOLDS {
        cards.push(card(
            index,
            sorcery("Hold"),
            KeywordSet::EMPTY,
            holding(hold),
        ));
    }
    let mut engine = bench_now(
        3_519,
        cards,
        [
            Seat::default().holding(hand),
            Seat::with(&[BEAR, ROCK]).holding(&[BEAR]),
        ],
    );
    to_main(&mut engine, me());
    for index in [BEAR, ROCK] {
        let id = the(&engine, ZoneLocation::Battlefield, index);
        tap(&mut engine, id);
    }
    engine
}

fn tap(engine: &mut Bench, id: ObjectId) {
    engine
        .state
        .object_mut(id)
        .expect("there")
        .status
        .insert(Status::TAPPED);
}

fn tapped(engine: &Bench, id: ObjectId) -> bool {
    let object = engine.state().object(id).expect("there");
    object.status.contains(Status::TAPPED)
}

/// Casts my `index` at their seat or at `object`.
fn cast(engine: &mut Bench, index: u32, object: Option<ObjectId>) {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    let answer = match object {
        None => PlayerAction::ChoosePlayer(them()),
        Some(object) => PlayerAction::ChooseTargets {
            objects: vec![object],
            players: vec![],
        },
    };
    engine.apply(me(), answer).expect("a legal target");
    settle(engine, me());
}

#[test]
fn what_is_named_stays_tapped_for_one_untap_step() {
    for (index, hold) in HOLDS {
        let mut engine = board(&[index]);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let rock = the(&engine, ZoneLocation::Battlefield, ROCK);
        let later = the(&engine, ZoneLocation::Hand(them()), BEAR);
        cast(&mut engine, index, None);
        // Another creature of theirs arrives after the spell resolved.
        let _ = engine.state.move_object(
            later,
            ZoneLocation::Battlefield,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        );
        tap(&mut engine, later);
        engine.refresh_offer();
        to_main(&mut engine, them());
        assert!(tapped(&engine, bear), "{hold:?}");
        assert!(!tapped(&engine, rock), "only creatures");
        assert_eq!(
            tapped(&engine, later),
            hold == UntapHold::AllInThatStep,
            "{hold:?}"
        );
        to_main(&mut engine, me());
        to_main(&mut engine, them());
        assert!(!tapped(&engine, bear), "the one after untaps it");
    }
}

/// "Their controller's next untap step" goes with the creature; "that
/// player's" stays with the player.
#[test]
fn a_stolen_creature_untaps_by_whose_step_was_said() {
    for (index, hold) in HOLDS {
        let mut engine = board(&[index, THEFT]);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        cast(&mut engine, index, None);
        cast(&mut engine, THEFT, Some(bear));
        to_main(&mut engine, them());
        assert!(tapped(&engine, bear), "not its controller's step");
        to_main(&mut engine, me());
        assert_eq!(
            tapped(&engine, bear),
            hold == UntapHold::ThoseInTheirStep,
            "{hold:?}"
        );
    }
}
