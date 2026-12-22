//! "Whenever a source you control deals noncombat damage to an opponent",
//! "whenever an opponent is dealt noncombat damage" and "deals combat damage
//! to a player or battle".
//!
//! Only what attackers and blockers deal in the combat damage step is combat
//! damage (CR 120.2a); what a spell or ability deals is not, during combat
//! too (CR 120.2b). Each damage event triggers once for each source and
//! player (CR 603.2c), and the trigger carries that source, that player and
//! that amount (CR 120.9).

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayerRel, TargetReq, TargetSpec, Trigger, spell, triggered,
};
use baylee_core::ids::Defender;

/// "Whenever a source you control deals noncombat damage to an opponent, you
/// gain that much life."
const EMBER: u32 = 9680;
/// "Whenever an opponent is dealt noncombat damage, that player loses 1
/// life. If that source is a creature, you gain 100 life", heard from the
/// source's side with any source.
const SPITE: u32 = 9681;
/// The same sentence heard from the player's side, gaining 10 life.
const WOUND: u32 = 9682;
/// "Whenever a creature you control deals combat damage to a player or
/// battle, if that source is a creature, you gain 100 life."
const SCOUT: u32 = 9683;
/// "{0} instant: Bolt deals 3 damage to any target."
const BOLT: u32 = 9684;
/// "{0} instant: Bolt deals 2 damage to each player and each creature."
const QUAKE: u32 = 9685;
/// A 1/1: "{0}: This deals 1 damage to any target."
const PINGER: u32 = 9686;
/// A vanilla 2/2.
const BEAR: u32 = 9687;
/// A battle with defense 5.
const SIEGE: u32 = 9688;
/// A planeswalker with loyalty 5.
const WALKER: u32 = 9689;

/// "If that source is a creature, you gain 100 life": the source the trigger
/// carries.
const THAT_CREATURE_GAINS: Effect = Effect::IfCondition {
    condition: Condition::ObjectMatches {
        what: &TargetSpec::EventObject,
        filter: &Filter::CREATURE,
    },
    then: &[Effect::gain_life(100)],
    otherwise: &[],
};
static EMBER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::DealsNoncombatDamageToPlayer {
        source: &Filter::ControlledByYou,
        player: PlayerRel::Opponent,
    },
    &[Effect::GainLife {
        amount: Amount::EventAmount,
    }],
)];
static SPITE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::DealsNoncombatDamageToPlayer {
        source: &Filter::Any,
        player: PlayerRel::Opponent,
    },
    &[
        Effect::LoseLife {
            amount: Amount::Fixed(1),
            target: PlayerRel::DamagedPlayer,
        },
        THAT_CREATURE_GAINS
    ],
)];
static WOUND_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::PlayerDealtNoncombatDamage(PlayerRel::Opponent),
    &[Effect::gain_life(10)],
)];
static SCOUT_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::DealsCombatDamageToPlayerOrBattle(&Filter::YOUR_CREATURE),
    &[THAT_CREATURE_GAINS],
)];
static BOLT_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::AnyTarget,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyTarget))
)];
static QUAKE_ABILITIES: &[AbilityDef] = &[spell!(&[
    Effect::DealDamage {
        amount: Amount::Fixed(2),
        target: TargetSpec::Player(PlayerRel::EachPlayer),
    },
    Effect::damage_each(2, &Filter::CREATURE),
])];
static PINGER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::AnyTarget,
    }],
    Some(TargetReq::one(TargetSpec::AnyTarget)),
)];

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let enchantment = |index, name, abilities| {
        card(
            index,
            face(name, "{2}", TypeSet::ENCHANTMENT),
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
    let siege = FaceDef {
        defense: Some(5),
        subtypes: &[baylee_core::generated::subtypes::battle::SIEGE],
        ..face("Quiet Siege", "{3}", TypeSet::BATTLE)
    };
    let walker = FaceDef {
        loyalty: Some(5),
        ..face("Quiet Walker", "{3}", TypeSet::PLANESWALKER)
    };
    let mut engine = bench_now(
        seed,
        vec![
            enchantment(EMBER, "Ember", EMBER_ABILITIES),
            enchantment(SPITE, "Spite", SPITE_ABILITIES),
            enchantment(WOUND, "Wound", WOUND_ABILITIES),
            enchantment(SCOUT, "Scout", SCOUT_ABILITIES),
            instant(BOLT, "Test Bolt", BOLT_ABILITIES),
            instant(QUAKE, "Test Quake", QUAKE_ABILITIES),
            card(
                PINGER,
                creature_face("Pinger", "{1}", 1, 1),
                KeywordSet::EMPTY,
                PINGER_ABILITIES,
            ),
            card(
                BEAR,
                creature_face("Bear", "{1}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            card(SIEGE, siege, KeywordSet::EMPTY, &[]),
            card(WALKER, walker, KeywordSet::EMPTY, &[]),
        ],
        seats,
    );
    // A Siege asks for its protector, one of my opponents (CR 310.11a).
    if let Pending::ChoosePlayer { player, options } = engine.pending().clone() {
        engine
            .apply(player, PlayerAction::ChoosePlayer(options[0]))
            .unwrap();
    }
    engine
}

/// Casts `index` from `seat`'s hand at one target and lets the stack empty.
fn burn(
    engine: &mut Bench,
    seat: PlayerId,
    index: u32,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    let spell = the(engine, ZoneLocation::Hand(seat), index);
    engine
        .apply(seat, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if !(objects.is_empty() && players.is_empty()) {
        engine
            .apply(
                seat,
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: players.to_vec(),
                },
            )
            .unwrap();
    }
    let active = engine.state().turn.active;
    settle(engine, active);
}

fn heard<const N: usize>(engine: &Bench, listeners: [u32; N]) -> [usize; N] {
    listeners.map(|index| triggered(engine, the(engine, ZoneLocation::Battlefield, index)))
}

const LISTENERS: [u32; 3] = [EMBER, SPITE, WOUND];

#[test]
fn a_burn_spell_is_a_source_i_control_dealing_noncombat_damage() {
    let mut engine = board(
        3480,
        [Seat::with(&LISTENERS).holding(&[BOLT]), Seat::default()],
    );
    to_main(&mut engine, me());
    burn(&mut engine, me(), BOLT, &[], &[them()]);
    assert_eq!(heard(&engine, LISTENERS), [1, 1, 1]);
    assert_eq!(life(&engine, me()), 20 + 3 + 10, "the amount is the bolt's");
    assert_eq!(
        life(&engine, them()),
        20 - 3 - 1,
        "and that player is theirs"
    );
}

#[test]
fn damage_to_me_or_to_a_permanent_is_not_heard() {
    let mut engine = board(
        3481,
        [
            Seat::with(&LISTENERS).holding(&[BOLT]),
            Seat::with(&[WALKER, BEAR]).holding(&[BOLT, BOLT]),
        ],
    );
    to_main(&mut engine, me());
    let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
    burn(&mut engine, me(), BOLT, &[walker], &[]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    let theirs = objects(&engine, ZoneLocation::Hand(them()), BOLT)[0];
    engine
        .apply(them(), PlayerAction::CastSpell { card: theirs })
        .unwrap();
    engine
        .apply(
            them(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![me()],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(heard(&engine, LISTENERS), [0, 0, 0]);
    assert_eq!(life(&engine, me()), 17);
}

#[test]
fn a_source_an_opponent_controls_is_theirs_and_only_any_source_hears_it() {
    let mut engine = board(
        3482,
        [Seat::with(&LISTENERS), Seat::default().holding(&[BOLT])],
    );
    to_main(&mut engine, me());
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    burn(&mut engine, them(), BOLT, &[], &[them()]);
    assert_eq!(heard(&engine, LISTENERS), [0, 1, 1]);
}

#[test]
fn one_event_triggers_for_each_opponent_it_damages() {
    let mut engine = board(
        3483,
        [
            Seat::with(&LISTENERS).holding(&[QUAKE]),
            Seat::with(&[BEAR]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    burn(&mut engine, me(), QUAKE, &[], &[]);
    assert_eq!(heard(&engine, LISTENERS), [2, 2, 2]);
    assert_eq!(life(&engine, me()), 20 - 2 + 2 * 2 + 2 * 10);
}

/// Attacks `defender` with my creatures of index `with`, in my first combat.
fn attack(engine: &mut Bench, with: &[u32], defender: Defender) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = with
        .iter()
        .map(|&index| (the(engine, ZoneLocation::Battlefield, index), defender))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

fn past_combat(engine: &mut Bench) {
    walk_until(engine, |e| {
        e.state().turn.phase == Phase::SecondMain && e.state().zones.stack_is_empty()
    });
}

#[test]
fn combat_damage_is_not_heard_and_an_attackers_ability_is() {
    let mut engine = board(
        3484,
        [
            Seat::with(&[EMBER, SPITE, WOUND, PINGER, BEAR]),
            Seat::default(),
        ],
    );
    attack(&mut engine, &[PINGER, BEAR], Defender::Player(them()));
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    let pinger = the(&engine, ZoneLocation::Battlefield, PINGER);
    activate(&mut engine, me(), pinger, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(heard(&engine, LISTENERS), [1, 1, 1], "the ability's damage");
    past_combat(&mut engine);
    assert_eq!(life(&engine, them()), 20 - 1 - 1 - 1 - 2, "both connected");
    assert_eq!(
        life(&engine, me()),
        20 + 1 + 10 + 100,
        "a creature dealt it"
    );
    assert_eq!(heard(&engine, LISTENERS), [1, 1, 1], "and combat's is not");
}

#[test]
fn combat_damage_to_a_battle_counts_as_to_a_player_and_to_a_planeswalker_does_not() {
    for (target, expected) in [(None, 1), (Some(SIEGE), 1), (Some(WALKER), 0)] {
        let mut engine = board(
            3485,
            [
                Seat::with(&[SCOUT, BEAR, SIEGE]).holding(&[BOLT]),
                Seat::with(&[WALKER]),
            ],
        );
        let defender = match target {
            None => Defender::Player(them()),
            Some(SIEGE) => Defender::Battle(the(&engine, ZoneLocation::Battlefield, SIEGE)),
            Some(other) => Defender::Planeswalker(the(&engine, ZoneLocation::Battlefield, other)),
        };
        attack(&mut engine, &[BEAR], defender);
        past_combat(&mut engine);
        assert_eq!(heard(&engine, [SCOUT]), [expected], "{target:?}");
        let gained = life(&engine, me()) - 20;
        assert_eq!(gained, if expected == 1 { 100 } else { 0 }, "that creature");
        // A noncombat source is no combat damage, whoever it hits.
        burn(&mut engine, me(), BOLT, &[], &[them()]);
        assert_eq!(heard(&engine, [SCOUT]), [expected], "{target:?}");
    }
}
