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
/// A vanilla -1/3, as Char-Rumbler prints it.
const HUSK: u32 = 9675;
/// A vanilla -2/3.
const WRAITH: u32 = 9676;
/// "{0}: Destroy each creature with the greatest power."
const LEVELLER: u32 = 9677;
/// "{0}: Tap each creature with the greatest power."
const SNARE: u32 = 9678;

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
static GREATEST: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::PowerEqualsAmount(&Amount::GreatestPowerAmong(&Filter::CREATURE)),
]);
static LEVELLER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::DestroyAll {
        filter: &GREATEST,
        no_regen: false,
    }],
    None,
)];
static SNARE_ABILITIES: &[AbilityDef] = &[free(&[Effect::TapAll { filter: &GREATEST }], None)];
static SURGE_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::PumpTarget {
        power: Amount::Fixed(4),
        toughness: Amount::Fixed(0),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];

const NEW: u16 = baylee_core::preset::RULES_REVISION;

fn board(mine: &[u32], theirs: &[u32]) -> Bench {
    board_at(NEW, mine, theirs)
}

fn board_at(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    let plain = |index, face| card(index, face, KeywordSet::EMPTY, &[]);
    let wagon = FaceDef {
        power: Some(9),
        toughness: Some(9),
        ..face("Idle Wagon", "{4}", TypeSet::ARTIFACT)
    };
    bench_at(
        revision,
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
            plain(HUSK, creature_face("Husk", "{3}", -1, 3)),
            plain(WRAITH, creature_face("Wraith", "{3}", -2, 3)),
            card(
                LEVELLER,
                face("Leveller", "{2}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                LEVELLER_ABILITIES,
            ),
            card(
                SNARE,
                face("Snare", "{2}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                SNARE_ABILITIES,
            ),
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

/// A comparison uses a negative power as it is (CR 107.1b), so a lone -1/3
/// has the greatest power. Below rules revision 6 the greatest was never less
/// than 0, and nobody had it.
#[test]
fn a_creature_of_negative_power_can_have_the_greatest() {
    for (revision, mine, expected, why) in [
        (NEW, &[CROWN][..], (20, 0), "only theirs, and it leads"),
        (NEW, &[CROWN, HUSK][..], (20, 0), "a tie below zero"),
        (NEW, &[CROWN, BEAR][..], (21, 1), "mine leads"),
        (5, &[CROWN][..], (21, 1), "nobody had the greatest"),
    ] {
        let mut engine = board_at(revision, mine, &[HUSK]);
        assert_eq!(after_combat(&mut engine), expected, "{revision}: {why}");
    }
}

/// The same comparison made by a resolving ability: a sweep that
/// destroys and one that taps.
#[test]
fn a_resolving_ability_finds_the_greatest_power_below_zero() {
    for (revision, found) in [(NEW, true), (5, false)] {
        let mut engine = board_at(revision, &[LEVELLER, WRAITH], &[HUSK]);
        to_main(&mut engine, me());
        let leveller = the(&engine, ZoneLocation::Battlefield, LEVELLER);
        activate(&mut engine, me(), leveller, 0);
        settle(&mut engine, me());
        let husks = objects(&engine, ZoneLocation::Battlefield, HUSK).len();
        assert_eq!(husks, usize::from(!found), "{revision}");
        the(&engine, ZoneLocation::Battlefield, WRAITH);

        let mut engine = board_at(revision, &[SNARE, WRAITH], &[HUSK]);
        to_main(&mut engine, me());
        let snare = the(&engine, ZoneLocation::Battlefield, SNARE);
        activate(&mut engine, me(), snare, 0);
        settle(&mut engine, me());
        let tapped = [HUSK, WRAITH].map(|index| {
            let id = the(&engine, ZoneLocation::Battlefield, index);
            let status = engine.state().object(id).unwrap().status;
            status.contains(crate::object::Status::TAPPED)
        });
        assert_eq!(tapped, [found, false], "{revision}");
    }
}
