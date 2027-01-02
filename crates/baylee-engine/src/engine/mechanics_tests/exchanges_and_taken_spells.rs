//! A life total exchanged with a creature's own power or
//! toughness (CR 701.12g), a spell under a new controller, creature types
//! lost, and "a creature with the greatest power among creatures that player
//! controls", played by cards nobody printed.
//!
//! - The exchange moves the life total and sets the value for good. A player
//!   who can't gain life can't be given more of it, and then the creature
//!   keeps what it had; a creature that has gone exchanges nothing.
//! - A creature spell taken over enters under its new controller; "you" in
//!   an instant is that player.
//! - Each opponent sacrifices one of their own strongest, whatever anybody
//!   else controls, and chooses between two that tie.

use super::*;
use baylee_cards_dsl::{Amount, Duration, Filter, Modifier, PlayerRel, TargetSpec, spell};

const WYRM: u32 = 7561;
const TREE: u32 = 7562;
const DROUGHT: u32 = 7563;
const EDICT: u32 = 7564;
const BEAR: u32 = 7565;
const TWIN: u32 = 7566;
const SALVE: u32 = 7567;
const TAKE: u32 = 7568;
const BLANK: u32 = 7569;
const PURSE: u32 = 7570;
const HASTY: u32 = 7571;

static TREE_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::ExchangeLifeWithSource {
            player: PlayerRel::You,
            toughness: true,
        }],
        None,
    ),
    free(
        &[Effect::ExchangeLifeWithSource {
            player: PlayerRel::Chosen,
            toughness: false,
        }],
        Some(TargetReq::one(TargetSpec::AnyPlayer)),
    ),
];
static DROUGHT_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
    Filter::This,
    Modifier::PlayersCantGainLife(PlayerRel::EachPlayer)
)];
static STRONGEST: Filter = Filter::GreatestPowerOfItsController(&Filter::CREATURE);
static COSTLIEST: Filter = Filter::GreatestManaValueOfItsController(&Filter::CREATURE);
static EDICT_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::SacrificeFilter {
            who: PlayerRel::EachOpponent,
            filter: &STRONGEST,
        }],
        None,
    ),
    free(
        &[Effect::SacrificeFilter {
            who: PlayerRel::EachOpponent,
            filter: &COSTLIEST,
        }],
        None,
    ),
];
static SALVE_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::GainLife {
    amount: Amount::Fixed(3),
}])];
static TAKE_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::GainControlOfSpell {
        target: TargetSpec::Spell(&Filter::Any),
    }],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];
static BLANK_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::AddTempModifier {
        target: TargetSpec::Object(&Filter::CREATURE),
        modifier: Modifier::LoseAllCreatureTypes,
        duration: Duration::UntilEndOfTurn,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
static PURSE_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::mana(baylee_cards_dsl::ManaColor::Green, 3)],
    None,
)];

fn table(mine: &[u32], hand: &[u32], theirs: &[u32], their_hand: &[u32]) -> Bench {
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
    let body = |index, name, cost, power, toughness, keywords, abilities| {
        card(
            index,
            creature_face(name, cost, power, toughness),
            keywords,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_560,
        vec![
            tool(DROUGHT, "Drought", DROUGHT_ABILITIES),
            tool(EDICT, "Edict", EDICT_ABILITIES),
            tool(BLANK, "Blank", BLANK_ABILITIES),
            tool(PURSE, "Purse", PURSE_ABILITIES),
            instant(SALVE, "Salve", SALVE_ABILITIES),
            instant(TAKE, "Take", TAKE_ABILITIES),
            body(WYRM, "Wyrm", "{1}{G}{G}", 7, 7, KeywordSet::EMPTY, &[]),
            body(
                TREE,
                "Tree",
                "{3}{G}",
                0,
                13,
                KeywordSet::EMPTY,
                TREE_ABILITIES,
            ),
            body(BEAR, "Bear", "{0}", 2, 2, KeywordSet::EMPTY, &[]),
            body(TWIN, "Twin", "{0}", 2, 1, KeywordSet::EMPTY, &[]),
            body(HASTY, "Shifter", "{0}", 1, 1, KeywordSet::CHANGELING, &[]),
        ],
        [
            Seat::with(mine).holding(hand).at(20),
            Seat::with(theirs).holding(their_hand).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Exchanges my life with the tree's toughness.
fn exchange(engine: &mut Bench) {
    let tree = on_board(engine, TREE);
    activate(engine, me(), tree, 0);
    settle(engine, me());
}

fn size(engine: &Bench, id: ObjectId) -> (Option<i16>, Option<i16>) {
    let now = engine.state().object(id).expect("there").characteristics();
    (now.power, now.toughness)
}

#[test]
fn my_life_and_its_toughness_change_places() {
    let mut engine = table(&[TREE], &[], &[], &[]);
    exchange(&mut engine);
    assert_eq!(life(&engine, me()), 13);
    let tree = on_board(&engine, TREE);
    assert_eq!(size(&engine, tree), (Some(0), Some(20)));
    to_main(&mut engine, them());
    assert_eq!(size(&engine, tree), (Some(0), Some(20)), "it has no end");
    to_main(&mut engine, me());
    exchange(&mut engine);
    assert_eq!(life(&engine, me()), 20);
    assert_eq!(size(&engine, tree), (Some(0), Some(13)));
}

#[test]
fn a_player_who_cannot_gain_life_leaves_the_creature_as_it_was() {
    let mut engine = table(&[TREE, DROUGHT], &[], &[], &[]);
    exchange(&mut engine);
    assert_eq!(life(&engine, me()), 13, "losing life is still possible");
    exchange(&mut engine);
    assert_eq!(life(&engine, me()), 13);
    let tree = on_board(&engine, TREE);
    assert_eq!(size(&engine, tree), (Some(0), Some(20)));
}

#[test]
fn another_players_life_becomes_its_power() {
    let mut engine = table(&[TREE], &[], &[], &[]);
    let tree = on_board(&engine, TREE);
    activate(&mut engine, me(), tree, 1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("a player to target");
    // It has no power, so that is the end of them.
    walk_until(&mut engine, |e| {
        e.state().zones.stack_is_empty() || matches!(e.pending(), Pending::GameOver(_))
    });
    assert_eq!(engine.state().players[1].life, 0);
    assert_eq!(size(&engine, tree).0, Some(20));
    assert_eq!(life(&engine, me()), 20);
}

/// Casts the first card of `seat`'s hand that is `index`.
fn cast(engine: &mut Bench, seat: PlayerId, index: u32) -> ObjectId {
    let card = the(engine, ZoneLocation::Hand(seat), index);
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("castable");
    card
}

/// I cast `mine`, and they take it over in response.
fn taken(mine: u32) -> Bench {
    let mut engine = table(&[], &[mine], &[], &[TAKE]);
    let spell = cast(&mut engine, me(), mine);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    cast(&mut engine, them(), TAKE);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                them(),
                PlayerAction::ChooseTargets {
                    objects: vec![spell],
                    players: vec![],
                },
            )
            .expect("the spell");
    }
    settle(&mut engine, me());
    engine
}

#[test]
fn a_creature_spell_taken_over_enters_for_its_new_controller() {
    let engine = taken(BEAR);
    let bear = on_board(&engine, BEAR);
    let bear = engine.state().object(bear).unwrap();
    assert_eq!((bear.controller, bear.owner), (them(), me()));
}

#[test]
fn the_new_controller_is_who_the_spell_calls_you() {
    let engine = taken(SALVE);
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 23));
    let salve = the(&engine, ZoneLocation::Graveyard(me()), SALVE);
    assert_eq!(engine.state().object(salve).unwrap().owner, me());
}

#[test]
fn each_opponent_gives_up_one_of_their_own_strongest() {
    let mut engine = table(&[EDICT, WYRM], &[], &[BEAR, TWIN, HASTY], &[]);
    let edict = on_board(&engine, EDICT);
    activate(&mut engine, me(), edict, 0);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("two of theirs tie");
    };
    let (bear, twin) = (on_board(&engine, BEAR), on_board(&engine, TWIN));
    assert_eq!(player, them());
    assert_eq!(options.len(), 2);
    assert!(options.contains(&bear) && options.contains(&twin));
    engine
        .apply(
            them(),
            PlayerAction::ChooseObjects {
                objects: vec![twin],
            },
        )
        .expect("either");
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, TWIN).is_empty());
    for left in [BEAR, HASTY, WYRM] {
        on_board(&engine, left);
    }
}

/// A mana value is compared among their own (CR 202.3), and a greater one on
/// my side changes nothing.
#[test]
fn each_opponent_gives_up_one_of_their_own_costliest() {
    let mut engine = table(&[EDICT, TREE], &[], &[BEAR, WYRM, HASTY], &[]);
    let edict = on_board(&engine, EDICT);
    activate(&mut engine, me(), edict, 1);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let wyrm = on_board(&engine, WYRM);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, [wyrm]);
    engine
        .apply(
            them(),
            PlayerAction::ChooseObjects {
                objects: vec![wyrm],
            },
        )
        .expect("the one there is");
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, WYRM).is_empty());
    for left in [BEAR, HASTY, TREE] {
        on_board(&engine, left);
    }
}

#[test]
fn a_changeling_loses_every_creature_type_for_the_turn() {
    let mut engine = table(&[BLANK, HASTY], &[], &[], &[]);
    let shifter = on_board(&engine, HASTY);
    let types = |engine: &Bench| {
        let now = engine.state().object(shifter).unwrap().characteristics();
        (now.subtypes, now.types)
    };
    let goblin = baylee_core::generated::subtypes::creature::GOBLIN;
    assert!(types(&engine).0.contains(goblin));
    let blank = on_board(&engine, BLANK);
    activate(&mut engine, me(), blank, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![shifter],
                players: vec![],
            },
        )
        .expect("a creature");
    settle(&mut engine, me());
    let (subtypes, types_now) = types(&engine);
    assert!(!subtypes.contains(goblin));
    assert!(types_now.contains(TypeSet::CREATURE));
    to_main(&mut engine, them());
    assert!(types(&engine).0.contains(goblin));
}
