//! "If you would lose the game, instead …" (`Modifier::InsteadOfLosing`),
//! a gain that becomes a loss (`LifeGainOp::Lose`), and counting cards with
//! the name of the spell that triggered.

use super::*;
use baylee_cards_dsl::{
    Amount, Duration, Filter, LifeGainOp, LossInstead, Modifier, PlayerRel, ReplacementRule,
    TargetSpec, Trigger, ZoneSel, spell, static_ability, triggered,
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
const DROUGHT: u32 = 99_755;
static DROUGHTS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::PlayersCantGainLife(PlayerRel::EachPlayer)
)];
const LICH: u32 = 99_757;
static LICHES: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::LifeGainDrawsInstead {
        who: PlayerRel::You,
    }
)];
const TWICE: u32 = 99_756;
static DRAW_TWICE: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ReplaceDrawWithDraws {
        who: PlayerRel::EachPlayer,
        skip_first_in_draw_step: false,
        condition: None,
        count: 2,
    },
)];
const SKULL: u32 = 99_760;
const WITHER: u32 = 99_761;
const LESSON: u32 = 99_762;
const SWELL: u32 = 99_763;
const SPEAKER: u32 = 99_764;
/// "Players can't gain life this turn", and what else a spell can say about a
/// gain for the turn.
static SKULLS: &[AbilityDef] = &[spell!(&[NO_GAIN])];
static WITHERS: &[AbilityDef] = &[spell!(&[for_the_turn(Modifier::LifeGainNoLifeInstead {
    who: PlayerRel::EachPlayer,
})])];
static LESSONS: &[AbilityDef] = &[spell!(&[for_the_turn(Modifier::LifeGainDrawsInstead {
    who: PlayerRel::EachPlayer,
})])];
static SWELLS: &[AbilityDef] = &[spell!(&[for_the_turn(Modifier::ModifyLifeGain {
    who: PlayerRel::EachPlayer,
    op: LifeGainOp::Multiply(2),
})])];
/// The first of them as the ability of a permanent.
static SPEAKERS: &[AbilityDef] = &[free(&[NO_GAIN], None)];
const NO_GAIN: Effect = for_the_turn(Modifier::PlayersCantGainLife(PlayerRel::EachPlayer));
const fn for_the_turn(says: Modifier) -> Effect {
    Effect::continuous(&Filter::Any, says, Duration::UntilEndOfTurn)
}
/// "You lose 25 life", "each player gains 3 life", taking an artifact, and
/// drawing a card.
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
    free(
        &[Effect::DrawCards {
            amount: Amount::Fixed(1),
        }],
        None,
    ),
];
const RUIN: u32 = 0;
const BLESS: u32 = 1;
const TAKE: u32 = 2;
const DRAW: u32 = 3;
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
    let chant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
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
            artifact(DROUGHT, "Drought", DROUGHTS),
            artifact(TWICE, "Twice", DRAW_TWICE),
            artifact(LICH, "Lich", LICHES),
            artifact(SPEAKER, "Speaker", SPEAKERS),
            chant(CHANT, "Chant", NOTHING),
            chant(HYMN, "Hymn", NOTHING),
            chant(SKULL, "Skull", SKULLS),
            chant(WITHER, "Wither", WITHERS),
            chant(LESSON, "Lesson", LESSONS),
            chant(SWELL, "Swell", SWELLS),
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

/// What my own permanents say about gaining life has gone back with them when
/// my life total becomes 20, and I draw seven cards and no more.
#[test]
fn starting_over_ends_my_own_rules_about_life() {
    for rule in [ECHOES, DROUGHT, LICH] {
        let mut engine = board(&[MIRROR, DOOR, rule], &[], &[]);
        door(&mut engine, RUIN);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20, "{rule}");
        let hand = engine.state().zones.list(ZoneLocation::Hand(me())).len();
        assert_eq!(hand, 7, "{rule}");
    }
}

/// I have a Door and what else is `mine`, and have taken the Mirror of an
/// opponent who has `others` too.
fn borrowed(mine: &[u32], others: &[u32]) -> Bench {
    borrowed_holding(mine, others, &[])
}

/// [`borrowed`] with these cards in my hand.
fn borrowed_holding(mine: &[u32], others: &[u32], hand: &[u32]) -> Bench {
    let mut engine = board(
        &[&[DOOR], mine].concat(),
        &[&[MIRROR], others].concat(),
        hand,
    );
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
    engine
}

/// My life once the Door has done what `ability` says, `None` if I lost.
fn after(engine: &mut Bench, ability: u32) -> Option<i32> {
    door(engine, ability);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::GameOver { .. })
            || (e.state().zones.stack_is_empty()
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == me()))
    });
    (!engine.state().players[0].has_lost()).then(|| {
        assert_eq!(objects(engine, ZoneLocation::Battlefield, MIRROR).len(), 1);
        life(engine, me())
    })
}

/// A borrowed Mirror stays, so what starting over does not cure loses the
/// game rather than being replaced for ever; a plain loss of life is cured.
/// The rise to the new total is a gain, and is no cure where something else
/// happens instead of it, unless that comes from a permanent of mine: those
/// have gone back first.
#[test]
fn a_borrowed_mirror_does_not_run_for_ever() {
    for (mine, others, poisoned, left) in [
        (&[][..], &[][..], false, Some(20)),
        (&[], &[], true, None),
        (&[], &[VORTEX], false, None),
        (&[], &[STUDY], false, None),
        (&[], &[REMEDY], false, None),
        (&[], &[DROUGHT], false, None),
        (&[], &[ECHOES], false, Some(45)),
        (&[ECHOES], &[], false, Some(20)),
        (&[LICH], &[], false, Some(20)),
        (&[DROUGHT], &[], false, Some(20)),
        (&[DROUGHT], &[DROUGHT], false, None),
    ] {
        let mut engine = borrowed(mine, others);
        if poisoned {
            engine.state.players[usize::from(me().get())].poison = 10;
        }
        assert_eq!(after(&mut engine, RUIN), left, "{mine:?} {others:?}");
    }
}

/// What a spell of mine said for the turn has not gone back with its card, so
/// a rise it forbids does not come and I lose, the same as by a permanent of
/// an opponent.
#[test]
fn what_my_spell_said_for_the_turn_outlasts_starting_over() {
    for (spell, left) in [
        (SKULL, None),
        (WITHER, None),
        (LESSON, None),
        (SWELL, Some(45)),
        (CHANT, Some(20)),
    ] {
        let mut engine = borrowed_holding(&[], &[], &[spell]);
        let card = the(&engine, ZoneLocation::Hand(me()), spell);
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("a spell for nothing");
        settle(&mut engine, me());
        assert_eq!(after(&mut engine, RUIN), left, "{spell}");
    }
}

/// The same said by an ability of a permanent of mine, which has gone back.
#[test]
fn what_my_ability_said_for_the_turn_outlasts_starting_over() {
    let mut engine = borrowed(&[SPEAKER], &[]);
    assert_eq!(life(&engine, me()), 20);
    let speaker = the(&engine, ZoneLocation::Battlefield, SPEAKER);
    activate(&mut engine, me(), speaker, 0);
    settle(&mut engine, me());
    assert_eq!(after(&mut engine, RUIN), None);
}

/// Two changes of the rise are applied in the order I say, and I am above 0
/// in both: 25 life, doubled and one more.
#[test]
fn a_rise_waits_for_its_order() {
    for (first, left) in [(ECHOES, 46), (MORE, 47)] {
        let mut engine = borrowed(&[], &[ECHOES, MORE]);
        door(&mut engine, RUIN);
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: crate::choice::ChoicePrompt::LifeGainReplacement,
                    ..
                }
            )
        });
        let first = the(&engine, ZoneLocation::Battlefield, first);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![first],
                },
            )
            .expect("one of the two");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), left);
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, MIRROR).len(), 1);
    }
}

/// Whoever draws from an empty library at 5 life starts over whatever becomes
/// of the rise to 20: at 5 they are not losing any more.
#[test]
fn an_empty_library_is_cured_without_the_life() {
    // The Door goes back with the cards in my graveyard.
    for (others, cards, left) in [
        (&[][..], 6, Some((20, 7))),
        (&[], 5, None),
        (&[VORTEX], 6, Some((5, 7))),
        (&[DROUGHT], 6, Some((5, 7))),
        // The 15 are drawn as well, and have to be there.
        (&[STUDY], 21, Some((5, 22))),
        (&[STUDY], 20, None),
        (&[TWICE], 13, Some((20, 14))),
        (&[TWICE], 12, None),
    ] {
        let mut engine = borrowed(&[], others);
        let state = &mut engine.state;
        let mine: Vec<ObjectId> = [ZoneLocation::Library(me()), ZoneLocation::Hand(me())]
            .into_iter()
            .flat_map(|zone| state.zones.list(zone).clone())
            .collect();
        assert!(mine.len() >= cards, "{}", mine.len());
        for (at, card) in mine.into_iter().enumerate() {
            let to = if at < cards {
                ZoneLocation::Graveyard(me())
            } else {
                ZoneLocation::Exile(me())
            };
            let _ = state.move_object(
                card,
                to,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            );
        }
        state.players[usize::from(me().get())].life = 5;
        let life = after(&mut engine, DRAW);
        let hand = engine.state().zones.list(ZoneLocation::Hand(me())).len();
        assert_eq!(life.map(|life| (life, hand)), left, "{others:?} {cards}");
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
