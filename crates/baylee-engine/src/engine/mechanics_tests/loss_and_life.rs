//! "If you would lose the game, instead …" (`Modifier::InsteadOfLosing`),
//! a gain that becomes a loss (`LifeGainOp::Lose`), and counting cards with
//! the name of the spell that triggered.

use super::*;
use baylee_cards_dsl::{
    Amount, Duration, Filter, LifeGainOp, LossInstead, Modifier, PlayerRel, TargetSpec, Trigger,
    ZoneSel, spell, static_ability, triggered,
};

const ANGEL: u32 = 99_740;
const THRONE: u32 = 99_741;
const MIRROR: u32 = 99_742;
const DOOR: u32 = 99_743;
const REMEDY: u32 = 99_744;
const SHRINE: u32 = 99_745;
const CHANT: u32 = 99_746;
const HYMN: u32 = 99_747;
const VORTEX: u32 = 99_748;
const STUDY: u32 = 99_749;
const ECHOES: u32 = 99_753;

static ANGELS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::InsteadOfLosing(LossInstead::ExileSource { life: None })
)];
static THRONES: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::InsteadOfLosing(LossInstead::ExileSource { life: Some(1) })
)];
static MIRRORS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::InsteadOfLosing(LossInstead::StartOver { draw: 7, life: 20 })
)];
static REMEDIES: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::ModifyLifeGain {
        who: PlayerRel::EachOpponent,
        op: LifeGainOp::Lose,
    }
)];
static VORTICES: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::LifeGainNoLifeInstead {
        who: PlayerRel::EachOpponent,
    }
)];
static STUDIES: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::LifeGainDrawsInstead {
        who: PlayerRel::EachOpponent,
    }
)];
/// Two changes of a gain whose order matters.
static ECHO: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::ModifyLifeGain {
        who: PlayerRel::EachPlayer,
        op: LifeGainOp::Multiply(2),
    }
)];
const MORE: u32 = 99_754;
static ONE_MORE: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::ModifyLifeGain {
        who: PlayerRel::EachPlayer,
        op: LifeGainOp::Add(1),
    }
)];
/// "You lose 25 life", "each player gains 3 life", and taking an artifact.
static DOORS: &[AbilityDef] = &[
    free(
        &[Effect::LoseLife {
            amount: Amount::Fixed(25),
            target: PlayerRel::You,
        }],
        None,
    ),
    free(
        &[Effect::GainLifeFor {
            amount: Amount::Fixed(3),
            who: PlayerRel::EachPlayer,
        }],
        None,
    ),
    free(
        &[Effect::GainControlEx {
            target: TargetSpec::Object(&Filter::ARTIFACT),
            to: PlayerRel::You,
            duration: Duration::Permanent,
            untap: false,
            haste_until_eot: false,
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT))),
    ),
];
const RUIN: u32 = 0;
const BLESS: u32 = 1;
const TAKE: u32 = 2;
/// "Whenever a player casts a spell, that player gains X life, where X is
/// the number of cards in all graveyards with the same name as that spell."
static SHRINES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::Any),
    &[Effect::GainLifeFor {
        amount: Amount::CountOf {
            filter: &Filter::SharesNameWithReference,
            zone: ZoneSel::GraveyardAll,
        },
        who: PlayerRel::EventPlayer,
    }]
)];
static NOTHING: &[AbilityDef] = &[spell!(&[Effect::GainLife {
    amount: Amount::Fixed(0),
}])];

fn board(mine: &[u32], theirs: &[u32], hand: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let chant = |index, name| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            NOTHING,
        )
    };
    let mut engine = bench(
        740,
        vec![
            artifact(ANGEL, "Angel", ANGELS),
            artifact(THRONE, "Throne", THRONES),
            artifact(MIRROR, "Mirror", MIRRORS),
            artifact(DOOR, "Door", DOORS),
            artifact(REMEDY, "Remedy", REMEDIES),
            artifact(SHRINE, "Shrine", SHRINES),
            artifact(VORTEX, "Vortex", VORTICES),
            artifact(STUDY, "Study", STUDIES),
            artifact(ECHOES, "Echoes", ECHO),
            artifact(MORE, "More", ONE_MORE),
            chant(CHANT, "Chant"),
            chant(HYMN, "Hymn"),
        ],
        [Seat::with(mine).holding(hand), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn door(engine: &mut Bench, ability: u32) {
    let door = the(engine, ZoneLocation::Battlefield, DOOR);
    activate(engine, me(), door, ability);
}

/// The source is exiled and the life total set; without it the next loss is
/// one.
#[test]
fn a_loss_exiles_the_source_instead() {
    for (source, after) in [(ANGEL, 20), (THRONE, 1)] {
        let mut engine = board(&[source, DOOR], &[], &[]);
        door(&mut engine, RUIN);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), after);
        assert_eq!(objects(&engine, ZoneLocation::Exile(me()), source).len(), 1);
        door(&mut engine, RUIN);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::GameOver { .. })
        });
        assert!(engine.state().players[0].has_lost());
    }
}

/// An opponent's saves nobody but them.
#[test]
fn an_opponents_replacement_is_theirs() {
    let mut engine = board(&[DOOR], &[ANGEL], &[]);
    door(&mut engine, RUIN);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::GameOver { .. })
    });
    assert!(engine.state().players[0].has_lost());
}

/// "Your life total becomes 20" is a gain of life (CR 119.5), so what turns a
/// gain into a loss leaves me as lost as before, and the Mirror is gone.
#[test]
fn a_rise_that_becomes_a_loss_is_no_rescue() {
    let mut engine = board(&[MIRROR, DOOR], &[REMEDY], &[]);
    door(&mut engine, RUIN);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::GameOver { .. })
    });
    assert!(engine.state().players[0].has_lost());
}

/// Everything I own goes back, seven cards are drawn, and I am at 20.
#[test]
fn a_loss_starts_over() {
    let mut engine = board(&[MIRROR, DOOR], &[ANGEL], &[CHANT, HYMN]);
    let chant = the(&engine, ZoneLocation::Hand(me()), CHANT);
    engine
        .apply(me(), PlayerAction::CastSpell { card: chant })
        .expect("a spell for nothing");
    settle(&mut engine, me());
    let count = |engine: &Bench| {
        let zones = &engine.state().zones;
        [
            ZoneLocation::Library(me()),
            ZoneLocation::Hand(me()),
            ZoneLocation::Graveyard(me()),
        ]
        .map(|zone| zones.list(zone).len())
    };
    let before = count(&engine);
    door(&mut engine, RUIN);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20);
    let owned = before.iter().sum::<usize>() + 2;
    // The Door's ability resolved without it.
    assert_eq!(count(&engine), [owned - 7, 7, 0]);
    let there = |index| objects(&engine, ZoneLocation::Battlefield, index).len();
    assert_eq!((there(MIRROR), there(DOOR), there(ANGEL)), (0, 0, 1));
}

/// A borrowed Mirror stays, so what starting over does not cure loses the
/// game rather than being replaced for ever; a plain loss of life is cured.
/// The rise to the new total is a gain, and is no cure where something else
/// happens instead of it, or nobody has said yet how much it is.
#[test]
fn a_borrowed_mirror_does_not_run_for_ever() {
    for (others, poisoned, after) in [
        (&[][..], false, Some(20)),
        (&[], true, None),
        (&[VORTEX], false, None),
        (&[STUDY], false, None),
        (&[REMEDY], false, None),
        (&[ECHOES], false, Some(45)),
        (&[ECHOES, MORE], false, None),
    ] {
        let mut engine = board(&[DOOR], &[&[MIRROR], others].concat(), &[]);
        door(&mut engine, TAKE);
        let mirror = the(&engine, ZoneLocation::Battlefield, MIRROR);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![mirror],
                    players: vec![],
                },
            )
            .expect("the Mirror is a target");
        settle(&mut engine, me());
        if poisoned {
            engine.state.players[usize::from(me().get())].poison = 10;
        }
        door(&mut engine, RUIN);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::GameOver { .. })
                || (e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me()))
        });
        let lost = engine.state().players[0].has_lost();
        assert_eq!(lost, after.is_none(), "{others:?}");
        if let Some(after) = after {
            assert_eq!(life(&engine, me()), after, "{others:?}");
            assert_eq!(objects(&engine, ZoneLocation::Battlefield, MIRROR).len(), 1);
        }
    }
}

/// My gain is a gain, the opponent's a loss of as much.
#[test]
fn an_opponents_gain_becomes_a_loss() {
    let mut engine = board(&[REMEDY, DOOR], &[], &[]);
    door(&mut engine, BLESS);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (23, 17));
}

/// Cards of the spell's name in every graveyard, and no others.
#[test]
fn cards_named_like_the_spell_are_counted() {
    let mut engine = board(&[SHRINE], &[], &[CHANT, CHANT, CHANT, HYMN]);
    let mut gained = Vec::new();
    for index in [CHANT, HYMN, CHANT, CHANT] {
        let before = life(&engine, me());
        let card = objects(&engine, ZoneLocation::Hand(me()), index)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("a spell for nothing");
        settle(&mut engine, me());
        gained.push(life(&engine, me()) - before);
    }
    assert_eq!(gained, [0, 0, 1, 2]);
}
