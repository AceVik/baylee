//! `Modifier::GrantEmergeCardManaCost` and `Filter::Emerged` against made-up
//! cards: emerge given to spells at their mana cost (CR 702.119a), beside an
//! emerge the card prints, and "if it emerged".

use super::*;
use crate::choice::{CastModeDesc, CastModeKind};
use crate::event::Cause;
use crate::object::Rider;
use crate::zone::Zone;
use baylee_cards_dsl::{Emerge, Filter, Modifier, PlayerRel, Trigger, ZoneRef, static_ability};
use baylee_core::generated::subtypes::creature::OCTOPUS;
use baylee_core::mana::ManaColor;

/// Gives your Octopus spells emerge, and loots for each creature that
/// emerged.
const PATRON: u32 = 99_780;
/// The loot alone: nothing it says gives emerge.
const WITNESS: u32 = 99_781;
/// {4}{U}, an Octopus that prints no emerge.
const PLAIN: u32 = 99_782;
/// {8}, an Octopus that prints emerge {5}{U}{U}.
const FIEND: u32 = 99_783;
/// {X}{U}, an Octopus.
const SWARM: u32 = 99_784;
/// {3}{G}, no Octopus: mana value 4 to sacrifice.
const OX: u32 = 99_785;
/// {4}{G}, no Octopus, in hand: nothing gives it emerge.
const ELK: u32 = 99_786;
/// "{0}: Destroy all Octopuses."
const NET: u32 = 99_787;

static OCTOPUS_SPELL: Filter = Filter::And(&[
    Filter::HasSubtype(OCTOPUS),
    Filter::ControlledByYou,
    Filter::InZone(ZoneRef::Stack),
]);
static YOURS_EMERGED: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Emerged]);
static OCTOPUSES: Filter = Filter::HasSubtype(OCTOPUS);

const LOOT: AbilityDef = baylee_cards_dsl::triggered!(
    Trigger::EntersBattlefield(&YOURS_EMERGED),
    &[
        Effect::draw(2),
        Effect::DiscardForPlayers {
            who: PlayerRel::You,
            count: 1
        }
    ]
);
static PATRONAGE: &[AbilityDef] = &[
    LOOT,
    static_ability!(OCTOPUS_SPELL, Modifier::GrantEmergeCardManaCost),
];
/// The Witness's second ability: something to do, so that what happened to
/// the board before it is looked at.
const LOOK: u32 = 1;
static WITNESSING: &[AbilityDef] = &[LOOT, free(&[Effect::gain_life(1)], None)];
static NETTING: &[AbilityDef] = &[free(&[Effect::destroy_all(&OCTOPUSES)], None)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let octopus = |name, cost, emerge| FaceDef {
        subtypes: &[OCTOPUS],
        emerge,
        ..creature_face(name, cost, 5, 5)
    };
    vec![
        plain(
            PATRON,
            creature_face("Patron", "{1}{B}{G}{U}", 3, 3),
            PATRONAGE,
        ),
        plain(WITNESS, creature_face("Witness", "{1}", 1, 1), WITNESSING),
        plain(PLAIN, octopus("Plain", "{4}{U}", None), &[]),
        plain(
            FIEND,
            octopus(
                "Fiend",
                "{8}",
                Some(Emerge::creature(ManaCost::parse("{5}{U}{U}"))),
            ),
            &[],
        ),
        plain(SWARM, octopus("Swarm", "{X}{U}", None), &[]),
        plain(OX, creature_face("Ox", "{3}{G}", 3, 4), &[]),
        plain(ELK, creature_face("Elk", "{4}{G}", 3, 4), &[]),
        plain(NET, face("Net", "{0}", TypeSet::ARTIFACT), NETTING),
    ]
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

fn add_pool(engine: &mut Bench, color: ManaColor, amount: u32) {
    engine.state.players[0].mana_pool.add(color, amount);
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
}

fn in_hand(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Hand(me()), index)
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn hand_size(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(me())).len()
}

/// The emerge prices the offer names for `card`.
fn emerges(engine: &Bench, card: ObjectId) -> Vec<ManaCost> {
    let (_, legal) = offer(engine);
    legal
        .cast_ways
        .iter()
        .filter(|(id, way)| *id == card && way.kind == CastModeKind::Emerge)
        .map(|(_, way)| way.cost)
        .collect()
}

fn cast(engine: &mut Bench, card: ObjectId) {
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the engine casts what it offered");
}

/// The ways asked about, once the pool pays for more than one.
#[track_caller]
fn asked(engine: &Bench) -> Vec<CastModeDesc> {
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected the ways to cast, got {:?}", engine.pending())
    };
    options
}

#[track_caller]
fn take(engine: &mut Bench, way: impl Fn(&CastModeDesc) -> bool) {
    let at = asked(engine)
        .iter()
        .position(way)
        .expect("that way is offered");
    engine
        .apply(me(), PlayerAction::ChooseMode(at))
        .expect("the engine takes the way it offered");
}

#[track_caller]
fn choose(engine: &mut Bench, object: ObjectId) {
    assert!(
        matches!(engine.pending(), Pending::ChooseCards { options, .. } if options.contains(&object)),
        "expected {object:?} among the options of {:?}",
        engine.pending()
    );
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![object],
            },
        )
        .expect("the engine takes an option it offered");
}

/// A spell the effect names is cast for its mana cost less the creature's
/// mana value; one it does not name is not, and neither is anything once the
/// effect is gone.
#[test]
fn a_named_spell_has_emerge_at_its_mana_cost_and_no_other_spell_has() {
    let mut engine = board(
        780,
        [
            Seat::with(&[PATRON, OX]).holding(&[PLAIN, ELK]),
            Seat::default(),
        ],
    );
    // {G} would pay the Elk's {4}{G} less the Ox's four, had it emerge.
    add_pool(&mut engine, ManaColor::Blue, 1);
    add_pool(&mut engine, ManaColor::Green, 1);
    let (plain, elk) = (in_hand(&engine, PLAIN), in_hand(&engine, ELK));
    assert_eq!(emerges(&engine, plain), [ManaCost::parse("{U}")]);
    assert!(emerges(&engine, elk).is_empty(), "no Octopus");
    let (_, legal) = offer(&engine);
    assert!(legal.castable.contains(&plain) && !legal.castable.contains(&elk));

    cast(&mut engine, plain);
    let ox = on_board(&engine, OX);
    choose(&mut engine, ox);
    let hand = hand_size(&engine);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert_eq!(hand_size(&engine), hand + 2, "two drawn before the discard");
    let discarded = engine.state().zones.list(ZoneLocation::Hand(me()))[0];
    choose(&mut engine, discarded);
    settle(&mut engine, me());
    assert_eq!(engine.state.object(ox).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state.object(plain).unwrap().zone, Zone::Battlefield);
    assert_eq!(engine.state.players[0].mana_pool.total(), 1, "{{U}} paid");
}

/// Elder Deep-Fiend's case: the emerge the card prints and the one it was
/// given are two ways to cast it, and each is paid at its own cost.
#[test]
fn a_printed_and_a_given_emerge_are_two_ways_and_each_pays_its_own_cost() {
    for (seed, way, left) in [(781, "{1}{U}{U}", 3), (782, "{4}", 2)] {
        let mut engine = board(
            seed,
            [Seat::with(&[PATRON, OX]).holding(&[FIEND]), Seat::default()],
        );
        add_pool(&mut engine, ManaColor::Colorless, 4);
        add_pool(&mut engine, ManaColor::Blue, 2);
        let fiend = in_hand(&engine, FIEND);
        let prices = [ManaCost::parse("{1}{U}{U}"), ManaCost::parse("{4}")];
        assert_eq!(emerges(&engine, fiend), prices);
        cast(&mut engine, fiend);
        take(&mut engine, |desc| desc.cost == ManaCost::parse(way));
        let context = engine.decision_context();
        assert_eq!(context.cast_mode, Some(CastModeKind::Emerge));
        assert_eq!(context.cost, Some(ManaCost::parse(way)), "the one chosen");
        let ox = on_board(&engine, OX);
        choose(&mut engine, ox);
        let pool = &engine.state.players[0].mana_pool;
        assert_eq!(pool.total(), left, "{way} was paid");
    }
}

/// The creature that gives the emerge can be the one sacrificed: the cost was
/// settled when the way was chosen (CR 601.2b), and it is paid in full though
/// nothing gives emerge any more (CR 601.2h).
#[test]
fn the_creature_that_gives_emerge_may_be_sacrificed_for_it() {
    let mut engine = board(
        783,
        [Seat::with(&[PATRON]).holding(&[FIEND]), Seat::default()],
    );
    add_pool(&mut engine, ManaColor::Colorless, 4);
    let fiend = in_hand(&engine, FIEND);
    assert_eq!(
        emerges(&engine, fiend),
        [ManaCost::parse("{1}{U}{U}"), ManaCost::parse("{4}")],
        "the offer counts mana that is not made yet"
    );
    let hand = hand_size(&engine);
    cast(&mut engine, fiend);
    let patron = on_board(&engine, PATRON);
    choose(&mut engine, patron);
    assert_eq!(engine.state.players[0].mana_pool.total(), 0);
    settle(&mut engine, me());
    assert_eq!(engine.state.object(fiend).unwrap().zone, Zone::Battlefield);
    assert_eq!(engine.state.object(patron).unwrap().zone, Zone::Graveyard);
    assert_eq!(hand_size(&engine), hand - 1, "nobody is left to draw");
}

/// "The emerge cost is equal to its mana cost", {X} and all: X is announced
/// (CR 601.2b) and the creature's mana value comes off the total.
#[test]
fn a_mana_cost_with_x_asks_for_x() {
    let mut engine = board(
        784,
        [Seat::with(&[PATRON, OX]).holding(&[SWARM]), Seat::default()],
    );
    // {5}{U} less four.
    add_pool(&mut engine, ManaColor::Colorless, 1);
    add_pool(&mut engine, ManaColor::Blue, 1);
    let swarm = in_hand(&engine, SWARM);
    cast(&mut engine, swarm);
    take(&mut engine, |desc| desc.kind == CastModeKind::Emerge);
    let ox = on_board(&engine, OX);
    choose(&mut engine, ox);
    let Pending::ChooseNumber { max, .. } = engine.pending().clone() else {
        panic!("expected X, got {:?}", engine.pending())
    };
    assert_eq!(max, 5);
    engine
        .apply(me(), PlayerAction::ChooseNumber(5))
        .expect("X is five");
    assert_eq!(engine.state.object(swarm).unwrap().x_value, 5);
    assert_eq!(engine.state.players[0].mana_pool.total(), 0);
}

/// "If it emerged": a printed emerge counts though nothing gave it one; the
/// same card cast for its mana cost, or put back onto the battlefield, did
/// not emerge (CR 400.7).
#[test]
fn only_a_creature_cast_for_its_emerge_cost_emerged() {
    let mut engine = board(
        785,
        [
            Seat::with(&[WITNESS, OX]).holding(&[FIEND, PLAIN]),
            Seat::default(),
        ],
    );
    let witness = on_board(&engine, WITNESS);
    add_pool(&mut engine, ManaColor::Colorless, 4);
    add_pool(&mut engine, ManaColor::Blue, 1);
    let plain = in_hand(&engine, PLAIN);
    cast(&mut engine, plain);
    settle(&mut engine, me());
    assert_eq!(engine.state.object(plain).unwrap().zone, Zone::Battlefield);
    assert_eq!(triggered(&engine, witness), 0, "cast for its mana cost");

    add_pool(&mut engine, ManaColor::Colorless, 1);
    add_pool(&mut engine, ManaColor::Blue, 2);
    let (fiend, ox) = (in_hand(&engine, FIEND), on_board(&engine, OX));
    cast(&mut engine, fiend);
    choose(&mut engine, ox);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert_eq!(triggered(&engine, witness), 1, "it emerged");
    let discarded = engine.state().zones.list(ZoneLocation::Hand(me()))[0];
    choose(&mut engine, discarded);
    settle(&mut engine, me());

    let state = engine.dev_state_mut(me()).expect("dev commands");
    for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(fiend, zone, ZonePosition::Top, Cause::DevCommand)
            .expect("the blink");
    }
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
    activate(&mut engine, me(), witness, LOOK);
    settle(&mut engine, me());
    assert_eq!(engine.state.object(fiend).unwrap().zone, Zone::Battlefield);
    assert_eq!(
        triggered(&engine, witness),
        1,
        "it came back without a cast"
    );
}

/// CR 603.4 asks "if it emerged" again as the trigger resolves: it did, though
/// it is gone by then.
#[test]
fn it_emerged_though_it_has_left_before_the_trigger_resolves() {
    let mut engine = board(
        786,
        [
            Seat::with(&[WITNESS, OX, NET]).holding(&[FIEND]),
            Seat::default(),
        ],
    );
    add_pool(&mut engine, ManaColor::Colorless, 1);
    add_pool(&mut engine, ManaColor::Blue, 2);
    let (fiend, ox) = (in_hand(&engine, FIEND), on_board(&engine, OX));
    let witness = on_board(&engine, WITNESS);
    cast(&mut engine, fiend);
    choose(&mut engine, ox);
    walk_until(&mut engine, |e| {
        triggered(e, witness) == 1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let hand = hand_size(&engine);
    let net = on_board(&engine, NET);
    activate(&mut engine, me(), net, 0);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert_eq!(engine.state.object(fiend).unwrap().zone, Zone::Graveyard);
    assert_eq!(hand_size(&engine), hand + 2);
}

/// Every game in which no card asks hashes as before: the fact is not kept.
#[test]
fn the_fact_is_kept_only_while_a_card_asks() {
    for (seed, asker) in [(787, None), (788, Some(WITNESS))] {
        let mut board_cards = vec![OX];
        board_cards.extend(asker);
        let seats = [Seat::with(&board_cards).holding(&[FIEND]), Seat::default()];
        // The pool of cards decides, so leave the readers out of it.
        let pool = cards()
            .into_iter()
            .filter(|def| asker.is_some() || def.index.get() == FIEND || def.index.get() == OX)
            .collect();
        let mut engine = bench(seed, pool, seats);
        to_main(&mut engine, me());
        add_pool(&mut engine, ManaColor::Colorless, 1);
        add_pool(&mut engine, ManaColor::Blue, 2);
        let (fiend, ox) = (in_hand(&engine, FIEND), on_board(&engine, OX));
        cast(&mut engine, fiend);
        choose(&mut engine, ox);
        assert_eq!(
            engine
                .state
                .object(fiend)
                .unwrap()
                .riders
                .contains(&Rider::Emerged),
            asker.is_some()
        );
    }
}
