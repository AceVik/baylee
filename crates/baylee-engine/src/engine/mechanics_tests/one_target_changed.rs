//! "Change a target of target spell to this creature" and its relatives (CR
//! 115.7), and what "any opponent may" pay, played by cards nobody printed.
//!
//! - One target moves and no other: the player says which, and has to where
//!   only one can. A target the spell could not have chosen is no answer, so
//!   nothing happens, and neither does it where the creature is one of the
//!   same group's targets already.
//! - "If it has only one target" leaves a spell with two alone.
//! - "That spell" is the one the trigger is about, whoever cast it.
//! - A price offered to the opponents is not offered to the player whose
//!   ability it is, nor to anybody who could not pay it.

use super::*;
use baylee_cards_dsl::effect::AnyPlayerCost;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetSpec, Trigger, spell, triggered};

const MAGNET: u32 = 7572;
const BOLT: u32 = 7573;
const PAIR: u32 = 7574;
const CURSE: u32 = 7575;
const SWAP: u32 = 7576;
const BEAR: u32 = 7577;
const TWIN: u32 = 7578;
const CATCHER: u32 = 7579;
const TOLL: u32 = 7580;
const BLOOD: u32 = 7581;
const REST: u32 = 7582;

const ANY_SPELL: TargetReq = TargetReq::one(TargetSpec::Spell(&Filter::Any));

static MAGNET_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::ChangeOneTarget {
        from: &Filter::Any,
        to: &Filter::This,
        sole: false,
    }],
    Some(ANY_SPELL),
)];
static SWAP_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::ChangeOneTarget {
        from: &Filter::CREATURE,
        to: &Filter::CREATURE,
        sole: true,
    }],
    Some(ANY_SPELL),
)];
static BOLT_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        target: TargetSpec::AnyTarget,
        amount: Amount::Fixed(1),
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyTarget))
)];
static PAIR_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        target: TargetSpec::Object(&Filter::CREATURE),
        amount: Amount::Fixed(1),
    }],
    targets = Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2))
)];
static CURSE_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        target: TargetSpec::AnyPlayer,
        amount: Amount::Fixed(1),
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
)];
static CATCHER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCastTargeting {
        who: PlayerRel::EachPlayer,
        spell: &Filter::Any,
        target: Some(&Filter::This),
        targets_you: false,
        only: false,
    },
    &[Effect::ChooseNewTargetsOfEvent]
)];
static TOLL_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AnyPlayerMayPayCost {
        cost: AnyPlayerCost::OfOpponents(&AnyPlayerCost::Discard(2)),
        on_payment: true,
        effects: &[Effect::SacrificeSelf],
    }],
    None,
)];
static BLOOD_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AnyPlayerMayPayCost {
        cost: AnyPlayerCost::PayLife(5),
        on_payment: true,
        effects: &[Effect::SacrificeSelf],
    }],
    None,
)];
static REST_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AnyPlayerMayPayCost {
        cost: AnyPlayerCost::OfOpponents(&AnyPlayerCost::Tap {
            filter: &Filter::CREATURE,
            count: 1,
        }),
        on_payment: true,
        effects: &[Effect::SacrificeSelf],
    }],
    None,
)];

fn table(mine: &[u32], hand: &[u32], theirs: &[u32], their_hand: &[u32], life: i32) -> Bench {
    let tool = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let instant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let body = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 5, 5),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_572,
        vec![
            body(MAGNET, "Magnet", MAGNET_ABILITIES),
            body(CATCHER, "Catcher", CATCHER_ABILITIES),
            body(BEAR, "Bear", &[]),
            body(TWIN, "Twin", &[]),
            tool(SWAP, "Swap", SWAP_ABILITIES),
            tool(TOLL, "Toll", TOLL_ABILITIES),
            tool(BLOOD, "Blood", BLOOD_ABILITIES),
            tool(REST, "Rest", REST_ABILITIES),
            instant(BOLT, "Bolt", BOLT_ABILITIES),
            instant(PAIR, "Pair", PAIR_ABILITIES),
            instant(CURSE, "Curse", CURSE_ABILITIES),
        ],
        [
            Seat::with(mine).holding(hand).at(20),
            Seat::with(theirs).holding(their_hand).at(life),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn damage(engine: &Bench, index: u32) -> u32 {
    engine
        .state()
        .object(on_board(engine, index))
        .expect("there")
        .damage
        .into()
}

fn aim(engine: &mut Bench, objects: Vec<ObjectId>, players: Vec<PlayerId>) {
    let choice = if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
        PlayerAction::ChoosePlayer(players[0])
    } else {
        PlayerAction::ChooseTargets { objects, players }
    };
    engine.apply(me(), choice).expect("a legal choice");
}

/// Casts `index` from my hand at these.
fn cast(
    engine: &mut Bench,
    index: u32,
    objects: Vec<ObjectId>,
    players: Vec<PlayerId>,
) -> ObjectId {
    let card = super::objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    aim(engine, objects, players);
    card
}

/// Uses the ability of my `index` at `spell`, and stops at the question it
/// asks as it resolves, if it asks one.
fn turn(engine: &mut Bench, index: u32, spell: ObjectId) -> Option<(Vec<ObjectId>, u8)> {
    let source = on_board(engine, index);
    activate(engine, me(), source, 0);
    aim(engine, vec![spell], vec![]);
    let above = engine.state().zones.list(ZoneLocation::Stack).len();
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
            || e.state().zones.list(ZoneLocation::Stack).len() < above
    });
    question(engine)
}

fn question(engine: &Bench) -> Option<(Vec<ObjectId>, u8)> {
    match engine.pending() {
        Pending::ChooseTargets { options, min, .. } => {
            Some((options.clone(), u8::try_from(*min).unwrap()))
        }
        _ => None,
    }
}

#[test]
fn the_only_target_has_to_become_the_magnet() {
    let mut engine = table(&[MAGNET, BEAR], &[BOLT], &[], &[], 20);
    let bolt = cast(&mut engine, BOLT, vec![], vec![them()]);
    let magnet = on_board(&engine, MAGNET);
    assert_eq!(turn(&mut engine, MAGNET, bolt), Some((vec![magnet], 1)));
    aim(&mut engine, vec![magnet], vec![]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 20);
    assert_eq!((damage(&engine, MAGNET), damage(&engine, BEAR)), (1, 0));
}

#[test]
fn a_spell_that_could_not_target_it_keeps_its_target() {
    let mut engine = table(&[MAGNET], &[CURSE], &[], &[], 20);
    let curse = cast(&mut engine, CURSE, vec![], vec![them()]);
    assert_eq!(turn(&mut engine, MAGNET, curse), None);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 19);
}

#[test]
fn one_of_two_targets_moves_and_the_other_stays() {
    let mut engine = table(&[MAGNET, BEAR, TWIN], &[PAIR], &[], &[], 20);
    let (bear, twin) = (on_board(&engine, BEAR), on_board(&engine, TWIN));
    let magnet = on_board(&engine, MAGNET);
    let pair = cast(&mut engine, PAIR, vec![bear, twin], vec![]);
    assert_eq!(turn(&mut engine, MAGNET, pair), Some((vec![magnet], 0)));
    aim(&mut engine, vec![], vec![]);
    assert_eq!(
        question(&engine),
        Some((vec![magnet], 1)),
        "the last that can change has to"
    );
    aim(&mut engine, vec![magnet], vec![]);
    settle(&mut engine, me());
    let hurt = [BEAR, TWIN, MAGNET].map(|index| damage(&engine, index));
    assert_eq!(hurt, [1, 0, 1]);
}

#[test]
fn the_first_change_is_the_last_question() {
    let mut engine = table(&[MAGNET, BEAR, TWIN], &[PAIR], &[], &[], 20);
    let (bear, twin) = (on_board(&engine, BEAR), on_board(&engine, TWIN));
    let magnet = on_board(&engine, MAGNET);
    let pair = cast(&mut engine, PAIR, vec![bear, twin], vec![]);
    turn(&mut engine, MAGNET, pair);
    aim(&mut engine, vec![magnet], vec![]);
    assert_eq!(question(&engine), None);
    settle(&mut engine, me());
    let hurt = [BEAR, TWIN, MAGNET].map(|index| damage(&engine, index));
    assert_eq!(hurt, [0, 1, 1]);
}

#[test]
fn it_cannot_be_both_of_two_targets() {
    let mut engine = table(&[MAGNET, BEAR], &[PAIR], &[], &[], 20);
    let (bear, magnet) = (on_board(&engine, BEAR), on_board(&engine, MAGNET));
    let pair = cast(&mut engine, PAIR, vec![bear, magnet], vec![]);
    assert_eq!(turn(&mut engine, MAGNET, pair), None);
    settle(&mut engine, me());
    assert_eq!((damage(&engine, MAGNET), damage(&engine, BEAR)), (1, 1));
}

#[test]
fn only_a_single_target_that_is_a_creature_is_swapped() {
    let mut engine = table(
        &[SWAP, BEAR, TWIN, MAGNET],
        &[PAIR, BOLT, BOLT],
        &[],
        &[],
        20,
    );
    let (bear, twin) = (on_board(&engine, BEAR), on_board(&engine, TWIN));
    let pair = cast(&mut engine, PAIR, vec![bear, twin], vec![]);
    assert_eq!(turn(&mut engine, SWAP, pair), None, "it has two");
    settle(&mut engine, me());

    let bolt = cast(&mut engine, BOLT, vec![], vec![them()]);
    assert_eq!(turn(&mut engine, SWAP, bolt), None, "a player");
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 19);

    let bolt = cast(&mut engine, BOLT, vec![bear], vec![]);
    let (options, min) = turn(&mut engine, SWAP, bolt).expect("a creature");
    assert_eq!(min, 1);
    assert!(options.contains(&twin) && !options.contains(&bear));
}

#[test]
fn the_spell_that_targeted_it_is_sent_elsewhere() {
    let mut engine = table(&[CATCHER], &[BOLT], &[BEAR], &[], 20);
    let catcher = on_board(&engine, CATCHER);
    cast(&mut engine, BOLT, vec![catcher], vec![]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().zones.stack_is_empty()
    });
    assert_eq!(question(&engine).map(|(_, min)| min), Some(0), "you may");
    let bear = on_board(&engine, BEAR);
    aim(&mut engine, vec![bear], vec![]);
    settle(&mut engine, me());
    assert_eq!((damage(&engine, CATCHER), damage(&engine, BEAR)), (0, 1));
}

/// Uses my `index`, and says who is asked whether to pay.
fn asked(engine: &mut Bench, index: u32) -> Option<PlayerId> {
    let source = on_board(engine, index);
    activate(engine, me(), source, 0);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().zones.stack_is_empty()
    });
    payer(engine)
}

fn payer(engine: &Bench) -> Option<PlayerId> {
    match engine.pending() {
        Pending::YesNo { player, .. } => Some(*player),
        _ => None,
    }
}

fn say(engine: &mut Bench, player: PlayerId, yes: bool) {
    engine
        .apply(player, PlayerAction::YesNo(yes))
        .expect("their question");
}

fn gone(engine: &Bench, index: u32) -> bool {
    objects(engine, ZoneLocation::Graveyard(me()), index).len() == 1
}

#[test]
fn an_opponent_discards_and_i_am_not_asked() {
    let mut engine = table(&[TOLL], &[BOLT, BOLT], &[], &[BEAR, TWIN], 20);
    assert_eq!(asked(&mut engine, TOLL), Some(them()));
    say(&mut engine, them(), false);
    assert_eq!(payer(&engine), None, "nobody else is an opponent of mine");
    assert!(!gone(&engine, TOLL));

    assert_eq!(asked(&mut engine, TOLL), Some(them()));
    say(&mut engine, them(), true);
    let cards = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(them()))
        .clone();
    let Pending::ChooseCards { options, min, .. } = engine.pending().clone() else {
        panic!("which two");
    };
    assert_eq!((options.len(), min), (cards.len(), 2));
    let given: Vec<ObjectId> = [BEAR, TWIN]
        .map(|index| the(&engine, ZoneLocation::Hand(them()), index))
        .to_vec();
    engine
        .apply(them(), PlayerAction::ChooseObjects { objects: given })
        .expect("theirs");
    settle(&mut engine, me());
    assert!(gone(&engine, TOLL));
    let hand = engine.state().zones.list(ZoneLocation::Hand(them())).len();
    assert_eq!(hand, cards.len() - 2);
}

#[test]
fn any_player_pays_life_who_has_it() {
    let mut engine = table(&[BLOOD], &[], &[], &[], 4);
    assert_eq!(asked(&mut engine, BLOOD), Some(me()));
    say(&mut engine, me(), false);
    assert_eq!(payer(&engine), None, "four life are not five");
    assert!(!gone(&engine, BLOOD));

    asked(&mut engine, BLOOD);
    say(&mut engine, me(), true);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (15, 4));
    assert!(gone(&engine, BLOOD));
}

#[test]
fn an_opponent_taps_a_creature_that_is_untapped() {
    let mut engine = table(&[REST, TWIN], &[], &[BEAR], &[], 20);
    assert_eq!(asked(&mut engine, REST), Some(them()));
    say(&mut engine, them(), true);
    let bear = on_board(&engine, BEAR);
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        assert_eq!(options, vec![bear], "their own only");
        engine
            .apply(them(), PlayerAction::ChooseObjects { objects: options })
            .expect("it");
    }
    settle(&mut engine, me());
    let bear = engine.state().object(bear).unwrap();
    assert!(bear.status.contains(crate::object::Status::TAPPED));
    assert!(gone(&engine, REST));

    let mut engine = table(&[REST, TWIN], &[], &[], &[], 20);
    assert_eq!(asked(&mut engine, REST), None, "nothing to tap");
}
