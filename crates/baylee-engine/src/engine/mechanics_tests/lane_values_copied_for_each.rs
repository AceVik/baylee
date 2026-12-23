//! "Copy that spell for each other creature you control that the spell could
//! target" (`Effect::CopyForEachItCouldTarget`, CR 707.10d), one copy for a
//! chosen creature (CR 707.10e), and "if you control one or more other
//! creatures that spell could target" (`Condition::EventSpellCouldTarget`).

use super::*;
use crate::choice::{TargetPrompt, TargetRef};
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayerRel, TargetReq, TargetSpec, Trigger, activated, spell,
    triggered,
};

const GRINDER: u32 = 99_960;
const MIRROR: u32 = 99_961;
const SPLITTER: u32 = 99_962;
const PRISM: u32 = 99_963;
const BEAR: u32 = 99_964;
const OX: u32 = 99_965;
const SHROUDED: u32 = 99_966;
const STING: u32 = 99_967;
const BOLT: u32 = 99_968;
const DENY: u32 = 99_969;
const SWERVE: u32 = 99_970;
const PINGER: u32 = 99_971;
const RELIC: u32 = 99_972;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const A_SPELL: TargetSpec = TargetSpec::Spell(&Filter::Any);
const AIMED_AT_ONE: TargetSpec = TargetSpec::SpellOrAbility(&Filter::TargetsOnePermanentOrPlayer);
static MINE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]);
static MY_OTHERS: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]);

const fn aimed_at_this(who: PlayerRel) -> Trigger {
    Trigger::SpellCastTargeting {
        who,
        spell: &Filter::INSTANT_OR_SORCERY,
        target: Some(&Filter::This),
        targets_you: false,
        only: true,
    }
}

const fn copies(controller: PlayerRel, others: &'static Filter, one: bool) -> Effect {
    Effect::CopyForEachItCouldTarget {
        target: TargetSpec::EventObject,
        controller,
        others,
        players: false,
        not_its_target: false,
        one,
    }
}

const fn damage(amount: i32, target: TargetSpec) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(amount),
        target,
    }
}

static GRINDERS: &[AbilityDef] = &[triggered!(
    aimed_at_this(PlayerRel::You),
    &[copies(PlayerRel::You, &MY_OTHERS, false)]
)];
static MIRRORS: &[AbilityDef] = &[triggered!(
    aimed_at_this(PlayerRel::EachPlayer),
    &[copies(PlayerRel::EventPlayer, &MY_OTHERS, false)]
)];
static SPLITTERS: &[AbilityDef] = &[triggered!(
    aimed_at_this(PlayerRel::You),
    &[copies(PlayerRel::You, &MY_OTHERS, true)],
    condition = Some(Condition::EventSpellCouldTarget(&MY_OTHERS))
)];
/// "Whenever you cast a spell that targets a single creature you control,
/// copy it for each other": the creature it targets, whichever that is.
static RELICS: &[AbilityDef] = &[triggered!(
    Trigger::SpellCastTargeting {
        who: PlayerRel::You,
        spell: &Filter::INSTANT_OR_SORCERY,
        target: Some(&MINE),
        targets_you: false,
        only: true,
    },
    &[Effect::CopyForEachItCouldTarget {
        target: TargetSpec::EventObject,
        controller: PlayerRel::You,
        others: &MINE,
        players: false,
        not_its_target: true,
        one: false,
    }]
)];
static PRISMS: &[AbilityDef] = &[spell!(
    &[Effect::CopyForEachItCouldTarget {
        target: AIMED_AT_ONE,
        controller: PlayerRel::You,
        others: &Filter::Any,
        players: true,
        not_its_target: true,
        one: false,
    }],
    targets = Some(TargetReq::one(AIMED_AT_ONE))
)];
static STINGS: &[AbilityDef] = &[spell!(
    &[damage(1, A_CREATURE)],
    targets = Some(TargetReq::one(A_CREATURE))
)];
static BOLTS: &[AbilityDef] = &[spell!(
    &[damage(3, TargetSpec::AnyTarget)],
    targets = Some(TargetReq::one(TargetSpec::AnyTarget))
)];
static DENIALS: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(TargetReq::one(A_SPELL))
)];
static SWERVES: &[AbilityDef] = &[spell!(
    &[Effect::ChooseNewTargets],
    targets = Some(TargetReq::one(A_SPELL))
)];
static PINGERS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[damage(1, TargetSpec::AnyTarget)],
    target = Some(TargetSpec::AnyTarget)
)];

/// What a spell is aimed at.
#[derive(Clone, Copy)]
enum At {
    Card(ObjectId),
    Player(PlayerId),
}
use At::{Card, Player};

fn board(seed: u64, mine: &[u32], theirs: &[u32], hand: &[u32], their_hand: &[u32]) -> Bench {
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{1}", 1, 9),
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
    let mut engine = bench_now(
        seed,
        vec![
            creature(GRINDER, "Echoing Grinder", GRINDERS),
            creature(MIRROR, "Mirrored Wyrm", MIRRORS),
            creature(SPLITTER, "Splitting Adept", SPLITTERS),
            creature(PINGER, "Needling Adept", PINGERS),
            creature(BEAR, "Plain Bear", &[]),
            creature(OX, "Plain Ox", &[]),
            card(
                SHROUDED,
                creature_face("Veiled Ox", "{1}", 1, 9),
                KeywordSet::SHROUD,
                &[],
            ),
            card(
                RELIC,
                face("Echoing Relic", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                RELICS,
            ),
            instant(PRISM, "Scattering Prism", PRISMS),
            instant(STING, "Small Sting", STINGS),
            instant(BOLT, "Plain Bolt", BOLTS),
            instant(DENY, "Plain Denial", DENIALS),
            instant(SWERVE, "Plain Swerve", SWERVES),
        ],
        [
            Seat::with(mine).holding(hand),
            Seat::with(theirs).holding(their_hand),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Casts the card and names its one target.
#[track_caller]
fn cast(engine: &mut Bench, seat: PlayerId, index: u32, at: At) {
    let card = the(engine, ZoneLocation::Hand(seat), index);
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("it is free");
    name(engine, seat, at);
}

#[track_caller]
fn name(engine: &mut Bench, seat: PlayerId, at: At) {
    let (objects, players) = match at {
        Card(id) => (vec![id], vec![]),
        Player(id) => (vec![], vec![id]),
    };
    engine
        .apply(seat, PlayerAction::ChooseTargets { objects, players })
        .expect("a legal target");
}

/// Passes until a question of targets or an empty stack.
fn on(engine: &mut Bench) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
            || (e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. }))
    });
}

fn hurt(engine: &Bench, index: u32) -> Vec<u32> {
    objects(engine, ZoneLocation::Battlefield, index)
        .into_iter()
        .map(|id| u32::from(engine.state().object(id).expect("there").damage))
        .collect()
}

/// What the spells on the stack are aimed at, from the bottom up.
fn aims(engine: &Bench) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .filter_map(|id| engine.state().object(*id)?.targets.first().copied())
        .collect()
}

/// Each other creature I control that it could target gets one, in the order
/// I name, and nobody else does.
#[test]
fn every_other_creature_gets_a_copy_in_my_order() {
    let mut engine = board(
        961,
        &[GRINDER, BEAR, OX, SHROUDED],
        &[PINGER],
        &[STING],
        &[],
    );
    let [grinder, bear, ox] = [GRINDER, BEAR, OX].map(|index| on_board(&engine, index));
    cast(&mut engine, me(), STING, Card(grinder));
    on(&mut engine);
    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        min,
        max,
        reason,
    } = engine.pending().clone()
    else {
        panic!("the order of two copies is asked");
    };
    assert_eq!((player, options, player_options), (me(), vec![ox], vec![]));
    assert_eq!((min, max), (0, 1), "it may stay as it is");
    let TargetPrompt::Retarget {
        current: TargetRef::Object(current),
        index: 0,
        of: 2,
    } = reason
    else {
        panic!("the first of two copies: {reason:?}");
    };
    assert_eq!(current.object, bear);
    name(&mut engine, me(), Card(ox));
    assert_eq!(
        aims(&engine),
        vec![grinder, ox, bear],
        "the ox's copy is under the bear's"
    );
    on(&mut engine);
    assert_eq!(
        [GRINDER, BEAR, OX, SHROUDED, PINGER].map(|index| hurt(&engine, index)),
        [vec![1], vec![1], vec![1], vec![0], vec![0]]
    );
}

/// Naming nothing keeps the order for all that are left, and the copies are
/// made although the original has been countered by then (CR 608.2h).
#[test]
fn a_countered_spell_is_still_copied() {
    let mut engine = board(962, &[GRINDER, BEAR, OX], &[], &[STING, DENY], &[]);
    let grinder = on_board(&engine, GRINDER);
    cast(&mut engine, me(), STING, Card(grinder));
    let sting = the(&engine, ZoneLocation::Stack, STING);
    cast(&mut engine, me(), DENY, Card(sting));
    on(&mut engine);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .expect("as they stand");
    on(&mut engine);
    assert_eq!(
        [GRINDER, BEAR, OX].map(|index| hurt(&engine, index)),
        [vec![0], vec![1], vec![1]]
    );
}

/// "Each other creature" is another than the one with the ability, whatever
/// the spell targets by now; "each other" of a spell that targets one of
/// several is another than its target.
#[test]
fn other_than_this_and_other_than_its_target_differ() {
    // Turned onto the bear before the trigger resolves: the bear gets a copy
    // beside the spell itself.
    let mut engine = board(963, &[GRINDER, BEAR], &[], &[STING, SWERVE], &[]);
    let [grinder, bear] = [GRINDER, BEAR].map(|index| on_board(&engine, index));
    cast(&mut engine, me(), STING, Card(grinder));
    let sting = the(&engine, ZoneLocation::Stack, STING);
    cast(&mut engine, me(), SWERVE, Card(sting));
    on(&mut engine);
    name(&mut engine, me(), Card(bear));
    on(&mut engine);
    assert_eq!(
        (hurt(&engine, GRINDER), hurt(&engine, BEAR)),
        (vec![0], vec![2])
    );

    let mut engine = board(964, &[RELIC, BEAR, OX], &[], &[STING], &[]);
    let bear = on_board(&engine, BEAR);
    cast(&mut engine, me(), STING, Card(bear));
    on(&mut engine);
    assert_eq!((hurt(&engine, BEAR), hurt(&engine, OX)), (vec![1], vec![1]));
}

/// "That player copies that spell for each other creature they control":
/// my dragon, their spell, their creatures and their copies.
#[test]
fn whoever_cast_it_copies_it_for_their_own_creatures() {
    let mut engine = board(965, &[MIRROR, BEAR], &[OX, PINGER], &[], &[STING]);
    to_main(&mut engine, them());
    let mirror = on_board(&engine, MIRROR);
    cast(&mut engine, them(), STING, Card(mirror));
    on(&mut engine);
    let Pending::ChooseTargets { player, .. } = engine.pending() else {
        panic!("two copies have an order");
    };
    assert_eq!(*player, them());
    let pinger = on_board(&engine, PINGER);
    name(&mut engine, them(), Card(pinger));
    let controllers: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .map(|id| engine.state().object(*id).expect("there").controller)
        .collect();
    assert_eq!(controllers, vec![them(); 3]);
    on(&mut engine);
    assert_eq!(
        [MIRROR, BEAR, OX, PINGER].map(|index| hurt(&engine, index)),
        [vec![1], vec![0], vec![1], vec![1]]
    );
}

/// "Choose one of those creatures": one copy, for the one named, and no
/// trigger at all while there is none.
#[test]
fn one_chosen_creature_gets_the_copy() {
    let mut engine = board(966, &[SPLITTER, BEAR, OX], &[], &[STING], &[]);
    let [splitter, bear, ox] = [SPLITTER, BEAR, OX].map(|index| on_board(&engine, index));
    cast(&mut engine, me(), STING, Card(splitter));
    on(&mut engine);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("one of two is chosen");
    };
    assert_eq!((options, min, max), (vec![bear, ox], 1, 1));
    name(&mut engine, me(), Card(ox));
    on(&mut engine);
    assert_eq!(
        [SPLITTER, BEAR, OX].map(|index| hurt(&engine, index)),
        [vec![1], vec![0], vec![1]]
    );

    let mut engine = board(967, &[SPLITTER, SHROUDED], &[OX], &[STING], &[]);
    let splitter = on_board(&engine, SPLITTER);
    cast(&mut engine, me(), STING, Card(splitter));
    assert_eq!(
        triggered(&engine, splitter),
        0,
        "nobody else to copy it for"
    );
    on(&mut engine);
    assert_eq!(
        (hurt(&engine, SPLITTER), hurt(&engine, OX)),
        (vec![1], vec![0])
    );
}

/// "For each other permanent or player": a spell or an ability, players among
/// what it could target; and a spell that targets a spell is no such spell.
#[test]
fn a_spell_or_ability_is_scattered_over_permanents_and_players() {
    let mut engine = board(968, &[PINGER, BEAR, SHROUDED], &[OX], &[BOLT, PRISM], &[]);
    cast(&mut engine, me(), BOLT, Player(them()));
    let bolt = the(&engine, ZoneLocation::Stack, BOLT);
    cast(&mut engine, me(), PRISM, Card(bolt));
    on(&mut engine);
    let Pending::ChooseTargets {
        options,
        player_options,
        reason: TargetPrompt::Retarget { of, .. },
        ..
    } = engine.pending().clone()
    else {
        panic!("four copies have an order");
    };
    assert_eq!((options.len(), player_options, of), (2, vec![me()], 4));
    name(&mut engine, me(), Player(me()));
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .expect("the rest as they stand");
    on(&mut engine);
    assert_eq!((life(&engine, me()), life(&engine, them())), (17, 17));
    assert_eq!(
        [PINGER, BEAR, SHROUDED, OX].map(|index| hurt(&engine, index)),
        [vec![3], vec![3], vec![0], vec![3]]
    );

    let mut engine = board(969, &[PINGER, BEAR], &[], &[PRISM, STING, DENY], &[]);
    let [pinger, bear] = [PINGER, BEAR].map(|index| on_board(&engine, index));
    activate(&mut engine, me(), pinger, 0);
    name(&mut engine, me(), Player(them()));
    cast(&mut engine, me(), STING, Card(bear));
    let sting = the(&engine, ZoneLocation::Stack, STING);
    cast(&mut engine, me(), DENY, Card(sting));
    let denial = the(&engine, ZoneLocation::Stack, DENY);
    let prism = the(&engine, ZoneLocation::Hand(me()), PRISM);
    engine
        .apply(me(), PlayerAction::CastSpell { card: prism })
        .expect("it is free");
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("what it copies");
    };
    assert_eq!(options.len(), 2, "the ability and the sting: {options:?}");
    assert!(!options.contains(&denial), "a spell is no permanent");
    let ability = *options
        .iter()
        .find(|id| **id != sting)
        .expect("the ability");
    name(&mut engine, me(), Card(ability));
    on(&mut engine);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .expect("as they stand");
    on(&mut engine);
    assert_eq!((life(&engine, me()), life(&engine, them())), (19, 19));
    assert_eq!(
        (hurt(&engine, PINGER), hurt(&engine, BEAR)),
        (vec![1], vec![1])
    );
}
