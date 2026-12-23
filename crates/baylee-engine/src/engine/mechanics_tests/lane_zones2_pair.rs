//! Two target cards in a graveyard that share a creature type (CR 601.2c):
//! each is offered only beside a partner, changelings included.
use super::*;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{Filter, PlayerRel, TargetReq, TargetSpec, spell};
use baylee_core::generated::subtypes::creature::{BEAR, WOLF};

const DIG: u32 = 8680;
const WOLF_ONE: u32 = 8681;
const WOLF_TWO: u32 = 8682;
const LONE_BEAR: u32 = 8683;
const MIMIC: u32 = 8684;

static PAIR: Filter = Filter::And(&[Filter::CREATURE, Filter::SharesCreatureTypeWithOtherTarget]);
const THERE: TargetSpec = TargetSpec::CardInGraveyard(&PAIR, PlayerRel::You);

static DIG_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        Effect::GraveyardToHand { target: THERE },
        Effect::WithSecondTarget(&[Effect::GraveyardToHand { target: THERE }]),
    ],
    targets = Some(TargetReq::one(THERE)),
    second_targets = Some(TargetReq::one(THERE)),
)];

fn cards() -> Vec<&'static CardDef> {
    let creature = |index, name, subtypes, keywords| {
        let face = FaceDef {
            subtypes,
            ..creature_face(name, "{2}", 2, 2)
        };
        card(index, face, keywords, &[])
    };
    vec![
        card(
            DIG,
            face("Dig", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            DIG_ABILITIES,
        ),
        creature(WOLF_ONE, "First Wolf", &[WOLF], KeywordSet::EMPTY),
        creature(WOLF_TWO, "Second Wolf", &[WOLF], KeywordSet::EMPTY),
        creature(LONE_BEAR, "Bear", &[BEAR], KeywordSet::EMPTY),
        creature(MIMIC, "Mimic", &[], KeywordSet::CHANGELING),
    ]
}

/// A game with `dead` in my graveyard and the spell in my hand.
fn table(dead: &[u32]) -> (Bench, ObjectId) {
    let mut hand = vec![DIG];
    hand.extend_from_slice(dead);
    let mut e = bench_now(
        8680,
        cards(),
        [Seat::default().holding(&hand), Seat::default()],
    );
    to_main(&mut e, me());
    for &index in dead {
        let id = the(&e, ZoneLocation::Hand(me()), index);
        e.state
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
    e.refresh_offer();
    let dig = the(&e, ZoneLocation::Hand(me()), DIG);
    (e, dig)
}

fn dead(e: &Bench, index: u32) -> ObjectId {
    the(e, ZoneLocation::Graveyard(me()), index)
}

#[track_caller]
fn choose(e: &mut Bench, expected: &[ObjectId], pick: ObjectId) {
    let Pending::ChooseTargets {
        mut options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("a target is asked for: {:?}", e.pending());
    };
    let mut expected = expected.to_vec();
    options.sort_unstable();
    expected.sort_unstable();
    assert_eq!((options, min, max), (expected, 1, 1));
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![pick],
            players: vec![],
        },
    )
    .unwrap();
}

#[test]
fn a_card_without_a_partner_is_no_target() {
    let (mut e, dig) = table(&[WOLF_ONE, WOLF_TWO, LONE_BEAR]);
    let [one, two, bear] = [WOLF_ONE, WOLF_TWO, LONE_BEAR].map(|index| dead(&e, index));
    e.apply(me(), PlayerAction::CastSpell { card: dig })
        .unwrap();
    choose(&mut e, &[one, two], one);
    choose(&mut e, &[two], two);
    settle(&mut e, me());
    let zone = |id| e.state().object(id).unwrap().zone;
    assert_eq!(
        [one, two, bear].map(zone),
        [Zone::Hand, Zone::Hand, Zone::Graveyard]
    );
}

#[test]
fn a_changeling_is_everyones_partner() {
    let (mut e, dig) = table(&[WOLF_ONE, LONE_BEAR, MIMIC]);
    let [wolf, bear, mimic] = [WOLF_ONE, LONE_BEAR, MIMIC].map(|index| dead(&e, index));
    e.apply(me(), PlayerAction::CastSpell { card: dig })
        .unwrap();
    choose(&mut e, &[wolf, bear, mimic], bear);
    choose(&mut e, &[mimic], mimic);
    settle(&mut e, me());
    let zone = |id| e.state().object(id).unwrap().zone;
    assert_eq!(
        [wolf, bear, mimic].map(zone),
        [Zone::Graveyard, Zone::Hand, Zone::Hand]
    );
}

/// Without two that share a type the spell has no legal targets.
#[test]
fn two_strangers_make_no_pair() {
    let (e, dig) = table(&[WOLF_ONE, LONE_BEAR]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority: {:?}", e.pending());
    };
    assert!(!legal.castable.contains(&dig));
    let (e, dig) = table(&[WOLF_ONE, WOLF_TWO]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority: {:?}", e.pending());
    };
    assert!(legal.castable.contains(&dig));
}
