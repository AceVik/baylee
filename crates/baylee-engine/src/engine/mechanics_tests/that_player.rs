//! "Target player … and target creature that player controls" of a spell, an
//! activated and a loyalty ability (CR 601.2c): the second question offers
//! what the first answer's player controls, and a first target that leaves no
//! second one is not offered.

use super::*;
use baylee_cards_dsl::{Amount, Filter, TargetSpec};

const BLAZE: u32 = 99_770;
const TOOL: u32 = 99_771;
const WALKER: u32 = 99_772;
const CUB: u32 = 99_773;
const BEAR: u32 = 99_774;

const THEIRS: TargetSpec = TargetSpec::ObjectOfFirstTargetsPlayer(&Filter::CREATURE);
const WHO: TargetSpec = TargetSpec::PlayerOrObject(&Filter::HasType(TypeSet::PLANESWALKER));
const FIRST: Option<TargetReq> = Some(TargetReq::one(WHO));
const ONE: Amount = Amount::Fixed(1);
/// "Deals 1 damage to target player or planeswalker and 1 damage to target
/// creature that player or that planeswalker's controller controls."
static BURN: &[Effect] = &[
    Effect::DealDamage {
        amount: ONE,
        target: WHO,
    },
    Effect::WithSecondTarget(&[Effect::DealDamage {
        amount: ONE,
        target: THEIRS,
    }]),
];
static SPELL: &[AbilityDef] = &[AbilityDef::Spell {
    effects: BURN,
    targets: FIRST,
    second_targets: Some(TargetReq::one(THEIRS)),
    third_targets: None,
    condition: None,
}];
const fn tool(second: TargetReq) -> AbilityDef {
    AbilityDef::Activated {
        cost: Cost::FREE,
        effects: BURN,
        targets: FIRST,
        second_targets: Some(second),
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    }
}
static TOOLS: &[AbilityDef] = &[
    tool(TargetReq::one(THEIRS)),
    tool(TargetReq::up_to(THEIRS, 1)),
];
static LOYALTY: &[AbilityDef] = &[AbilityDef::Loyalty {
    cost: 1,
    effects: BURN,
    targets: FIRST,
    second_targets: Some(TargetReq::up_to(THEIRS, 1)),
    third_targets: None,
}];

fn board(mine: &[u32], theirs: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let walker = FaceDef {
        loyalty: Some(4),
        ..face("Walker", "{0}", TypeSet::PLANESWALKER)
    };
    let cards = vec![
        card(BLAZE, face("Blaze", "{0}", TypeSet::INSTANT), none, SPELL),
        card(TOOL, face("Tool", "{0}", TypeSet::ARTIFACT), none, TOOLS),
        card(WALKER, walker, none, LOYALTY),
        card(CUB, creature_face("Cub", "{0}", 1, 3), none, &[]),
        card(BEAR, creature_face("Bear", "{0}", 2, 3), none, &[]),
    ];
    let mine = Seat::with(mine).holding(&[BLAZE]);
    let mut engine = bench(770, cards, [mine, Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

/// The options of the target question that is open.
fn asked(engine: &Bench) -> (Vec<ObjectId>, Vec<PlayerId>) {
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending()
    else {
        panic!("no target question: {:?}", engine.pending());
    };
    (options.clone(), player_options.clone())
}

fn answer(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    let (objects, players) = (objects.to_vec(), players.to_vec());
    engine
        .apply(me(), PlayerAction::ChooseTargets { objects, players })
        .expect("a target it offered");
}

/// The three ways to announce it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Spell,
    Ability,
    Loyalty,
}

fn announce(engine: &mut Bench, way: Way) {
    match way {
        Way::Spell => {
            let card = the(engine, ZoneLocation::Hand(me()), BLAZE);
            engine
                .apply(me(), PlayerAction::CastSpell { card })
                .expect("castable");
        }
        Way::Ability => {
            let tool = the(engine, ZoneLocation::Battlefield, TOOL);
            activate(engine, me(), tool, 0);
        }
        Way::Loyalty => {
            let walker = the(engine, ZoneLocation::Battlefield, WALKER);
            activate(engine, me(), walker, 0);
        }
    }
}

fn marked(engine: &Bench, index: u32) -> u16 {
    let id = the(engine, ZoneLocation::Battlefield, index);
    engine.state().object(id).expect("in play").damage
}

#[test]
fn the_second_target_belongs_to_the_player_named_first() {
    for way in [Way::Spell, Way::Ability, Way::Loyalty] {
        for (player, theirs, other) in [(them(), BEAR, CUB), (me(), CUB, BEAR)] {
            let mut engine = board(&[TOOL, WALKER, CUB], &[BEAR]);
            announce(&mut engine, way);
            let (_, players) = asked(&engine);
            assert_eq!(players.len(), 2, "{way:?}");
            answer(&mut engine, &[], &[player]);
            let creature = the(&engine, ZoneLocation::Battlefield, theirs);
            assert_eq!(asked(&engine), (vec![creature], vec![]), "{way:?}");
            answer(&mut engine, &[creature], &[]);
            settle(&mut engine, me());
            assert_eq!(life(&engine, player), 19, "{way:?}");
            assert_eq!((marked(&engine, theirs), marked(&engine, other)), (1, 0));
        }
    }
}

/// "… or that planeswalker's controller controls."
#[test]
fn a_planeswalker_names_its_controller() {
    for way in [Way::Spell, Way::Ability] {
        let mut engine = board(&[TOOL, CUB], &[WALKER, BEAR]);
        let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        announce(&mut engine, way);
        answer(&mut engine, &[walker], &[]);
        assert_eq!(asked(&engine), (vec![bear], vec![]), "{way:?}");
        answer(&mut engine, &[bear], &[]);
        settle(&mut engine, me());
        assert_eq!(marked(&engine, BEAR), 1);
    }
}

/// CR 601.2c: every instance needs a legal target, so a player with no
/// creature is no first target, and with no creature at all the spell cannot
/// be cast. "Up to one" asks for none.
#[test]
fn a_first_target_without_a_second_is_not_offered() {
    for way in [Way::Spell, Way::Ability] {
        let mut engine = board(&[TOOL, CUB], &[]);
        announce(&mut engine, way);
        assert_eq!(asked(&engine), (vec![], vec![me()]), "{way:?}");
    }
    let mut engine = board(&[TOOL], &[]);
    let (_, legal) = offer(&engine);
    let blaze = the(&engine, ZoneLocation::Hand(me()), BLAZE);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    assert!(!legal.castable.contains(&blaze));
    let offered: Vec<u32> = legal
        .abilities
        .iter()
        .filter(|(source, _)| *source == tool)
        .map(|(_, index)| *index)
        .collect();
    assert_eq!(offered, [1], "only \"up to one\"");
    activate(&mut engine, me(), tool, 1);
    assert_eq!(asked(&engine).1.len(), 2);
    answer(&mut engine, &[], &[them()]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 19);
}
