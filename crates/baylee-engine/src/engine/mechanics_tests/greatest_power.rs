//! "The creature with the greatest power among creatures on the battlefield",
//! ties included, as `Filter::CREATURE` beside `Filter::PowerEqualsAmount` of
//! `Amount::GreatestPowerAmong(&Filter::CREATURE)`: the composition the
//! transcoder reads the sentence into. Asked as an intervening "if" (CR
//! 603.4), when the ability would trigger and again as it resolves.

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, Duration, Filter, PlayerRel, StepKind, TargetReq, TargetSpec, Trigger,
    ZoneSel, spell, triggered,
};

/// "At the beginning of combat on your turn, if you control each creature
/// with the greatest power, you gain 1 life."
const CROWN: u32 = 9670;
/// A vanilla 3/3.
const OGRE: u32 = 9671;
/// A vanilla 2/2.
const BEAR: u32 = 9672;
/// A permanent that is no creature and prints a power of 9, as an uncrewed
/// Vehicle does.
const WAGON: u32 = 9673;
/// "{0} instant: Target creature gets +4/+0 until end of turn."
const SURGE: u32 = 9674;

static RIVAL_GREATEST: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::PowerEqualsAmount(&Amount::GreatestPowerAmong(&Filter::CREATURE)),
    Filter::Not(&Filter::ControlledByYou),
]);
static A_RIVAL_LEADS: Condition = Condition::AmountAtLeast(
    Amount::CountOf {
        filter: &RIVAL_GREATEST,
        zone: ZoneSel::Battlefield,
    },
    1,
);
static CROWN_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::CombatBegin,
        whose: PlayerRel::You,
    },
    &[Effect::gain_life(1)],
    condition = Some(Condition::Not(&A_RIVAL_LEADS)),
)];
static SURGE_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::PumpTarget {
        power: Amount::Fixed(4),
        toughness: Amount::Fixed(0),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];

fn board(mine: &[u32], theirs: &[u32]) -> Bench {
    let plain = |index, face| card(index, face, KeywordSet::EMPTY, &[]);
    let wagon = FaceDef {
        power: Some(9),
        toughness: Some(9),
        ..face("Idle Wagon", "{4}", TypeSet::ARTIFACT)
    };
    bench_now(
        3470,
        vec![
            card(
                CROWN,
                face("Crown of the Strong", "{2}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                CROWN_ABILITIES,
            ),
            plain(OGRE, creature_face("Ogre", "{3}", 3, 3)),
            plain(BEAR, creature_face("Bear", "{2}", 2, 2)),
            plain(WAGON, wagon),
            card(
                SURGE,
                face("Surge", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                SURGE_ABILITIES,
            ),
        ],
        [Seat::with(mine), Seat::with(theirs).holding(&[SURGE])],
    )
}

/// My life and the crown's triggers once my first combat is over.
fn after_combat(engine: &mut Bench) -> (i32, usize) {
    walk_until(engine, |e| {
        e.state().turn.phase == Phase::SecondMain && e.state().zones.stack_is_empty()
    });
    let crown = the(engine, ZoneLocation::Battlefield, CROWN);
    (life(engine, me()), triggered(engine, crown))
}

#[test]
fn only_a_board_that_holds_every_greatest_creature_meets_the_condition() {
    for (theirs, expected, why) in [
        (&[BEAR][..], (21, 1), "mine alone is the greatest"),
        (&[OGRE][..], (20, 0), "a tie is one I do not control"),
        (&[WAGON][..], (21, 1), "a printed power on no creature"),
    ] {
        let mut engine = board(&[CROWN, OGRE], theirs);
        assert_eq!(after_combat(&mut engine), expected, "{why}");
    }
}

#[test]
fn a_pump_in_response_fails_the_condition_as_it_resolves() {
    let mut engine = board(&[CROWN, OGRE], &[BEAR]);
    walk_until(&mut engine, |e| {
        !e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == them())
    });
    let surge = the(&engine, ZoneLocation::Hand(them()), SURGE);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    engine
        .apply(them(), PlayerAction::CastSpell { card: surge })
        .unwrap();
    engine
        .apply(
            them(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    assert_eq!(
        after_combat(&mut engine),
        (20, 1),
        "it triggered, and the bear outgrew the ogre before it resolved"
    );
}
