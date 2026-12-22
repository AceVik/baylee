//! "Can't attack", "can't block" and "can't be blocked" said about a creature
//! by something else are rules (CR 613.11), not abilities of the creature:
//! what takes its abilities leaves them.

use super::*;
use crate::combat::{can_attack, can_block};
use baylee_cards_dsl::{Duration, Filter, Modifier, TargetSpec, static_ability};
use baylee_core::preset::RULES_REVISION;

const BEAR: u32 = 99_730;
const TETHER: u32 = 99_731;
const HUMBLE: u32 = 99_732;
const COWARD: u32 = 99_733;
const SLIPPERY: u32 = 99_734;
const SPEAKER: u32 = 99_735;
const LATE_TETHER: u32 = 99_736;
const HERMIT: u32 = 99_737;
const MARAUDER: u32 = 99_738;

const HELD: KeywordSet = KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK);

static BOUND: &[AbilityDef] = &[static_ability!(
    Filter::OPPONENT_CREATURE,
    Modifier::AddKeyword(HELD)
)];
static HUMBLING: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::LoseAllAbilities
)];
/// "This creature gains 'This creature can't be blocked.'"
static GAINS: &[AbilityDef] = &[free(
    &[Effect::continuous(
        &Filter::This,
        Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
        Duration::Indefinitely,
    )],
    None,
)];
/// "This creature gains 'This creature can't be blocked' until end of turn."
static GAINS_FOR_A_TURN: &[AbilityDef] = &[free(
    &[Effect::continuous(
        &Filter::This,
        Modifier::GrantStatic {
            filter: &Filter::This,
            modifier: &Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
        },
        Duration::UntilEndOfTurn,
    )],
    None,
)];
/// "Target creature can't be blocked this turn."
static SPEAKS: &[AbilityDef] = &[free(
    &[Effect::PumpTarget {
        power: baylee_cards_dsl::Amount::Fixed(0),
        toughness: baylee_cards_dsl::Amount::Fixed(0),
        keywords: KeywordSet::UNBLOCKABLE,
        duration: Duration::UntilEndOfTurn,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
/// "This creature can't attack" as its own static ability.
static STAYS_HOME: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::AddKeyword(KeywordSet::CANT_ATTACK)
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{0}", TypeSet::ENCHANTMENT);
    vec![
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(TETHER, enchantment("Tether"), BOUND),
        plain(LATE_TETHER, enchantment("Late Tether"), BOUND),
        plain(HUMBLE, enchantment("Humble"), HUMBLING),
        card(COWARD, creature_face("Coward", "{0}", 2, 2), HELD, &[]),
        plain(SLIPPERY, creature_face("Slippery", "{0}", 2, 2), GAINS),
        plain(
            MARAUDER,
            creature_face("Marauder", "{0}", 2, 2),
            GAINS_FOR_A_TURN,
        ),
        plain(SPEAKER, creature_face("Speaker", "{0}", 2, 2), SPEAKS),
        plain(HERMIT, creature_face("Hermit", "{0}", 2, 2), STAYS_HOME),
    ]
}

fn board(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    let seats = [Seat::with(mine), Seat::with(theirs)];
    let mut engine = bench_at(revision, 731, cards(), seats);
    to_main(&mut engine, me());
    engine
}

fn attacks(engine: &Bench, index: u32) -> bool {
    can_attack(
        engine.state(),
        me(),
        the(engine, ZoneLocation::Battlefield, index),
    )
}

/// CR 613.11: the rule stands over a creature without abilities, whichever
/// of the two came first. Below revision 6 the older rule was taken too.
#[test]
fn another_objects_restriction_outlives_the_creatures_abilities() {
    for (revision, older_rule_stands) in [(5, false), (RULES_REVISION, true)] {
        for (theirs, stands) in [
            (&[TETHER, HUMBLE], older_rule_stands),
            (&[HUMBLE, TETHER], true),
            (&[TETHER, LATE_TETHER], true),
        ] {
            let engine = board(revision, &[BEAR], theirs);
            assert_eq!(!attacks(&engine, BEAR), stands, "{revision}: {theirs:?}");
        }
        let blocker = board(revision, &[TETHER, HUMBLE, BEAR], &[COWARD]);
        assert_eq!(
            !can_block(
                blocker.state(),
                them(),
                the(&blocker, ZoneLocation::Battlefield, COWARD),
                the(&blocker, ZoneLocation::Battlefield, BEAR),
            ),
            older_rule_stands,
            "{revision}: a creature that lost its own rule is still held by the other's"
        );
    }
}

/// A creature's own sentence is an ability of it, printed or static, and goes
/// with its abilities.
#[test]
fn a_creatures_own_restriction_goes_with_its_abilities() {
    for revision in [5, RULES_REVISION] {
        for own in [COWARD, HERMIT] {
            let bound = board(revision, &[own], &[]);
            assert!(!attacks(&bound, own), "{revision}: {own}");
            let free = board(revision, &[own], &[HUMBLE]);
            assert!(attacks(&free, own), "{revision}: {own}");
        }
    }
}

fn unblockable(engine: &Bench, index: u32) -> bool {
    !can_block(
        engine.state(),
        them(),
        the(engine, ZoneLocation::Battlefield, BEAR),
        the(engine, ZoneLocation::Battlefield, index),
    )
}

fn humble_everything(engine: &mut Bench) {
    let state = engine.dev_state_mut(me()).expect("dev commands");
    let humble = state.next_timestamp();
    state.effects.register(crate::effects::ContinuousEffect {
        id: baylee_core::ids::EffectId::new(0),
        source: None,
        controller: me(),
        origin: crate::effects::EffectOrigin::Resolution,
        layer: baylee_cards_dsl::Layer::Ability,
        timestamp: humble,
        duration: Duration::Indefinitely,
        filter: crate::effects::EffectFilter::Dsl(&Filter::CREATURE),
        modifier: Modifier::LoseAllAbilities,
    });
    state.refresh_characteristics();
}

/// "Target creature can't be blocked this turn" is a rule about it; "gains
/// 'This creature can't be blocked'" is an ability it can lose.
#[test]
fn a_spoken_rule_stays_and_a_gained_one_is_lost() {
    for (revision, stays) in [(5, false), (RULES_REVISION, true)] {
        let mut engine = board(revision, &[SPEAKER, SLIPPERY, MARAUDER], &[BEAR]);
        let speaker = the(&engine, ZoneLocation::Battlefield, SPEAKER);
        for gains in [SLIPPERY, MARAUDER] {
            let gains = the(&engine, ZoneLocation::Battlefield, gains);
            activate(&mut engine, me(), gains, 0);
            settle(&mut engine, me());
        }
        activate(&mut engine, me(), speaker, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![speaker],
                    players: vec![],
                },
            )
            .expect("the speaker names itself");
        settle(&mut engine, me());
        for index in [SPEAKER, SLIPPERY, MARAUDER] {
            assert!(unblockable(&engine, index), "{revision}: {index}");
        }
        humble_everything(&mut engine);
        assert_eq!(unblockable(&engine, SPEAKER), stays, "{revision}");
        assert!(!unblockable(&engine, SLIPPERY), "{revision}");
        assert!(!unblockable(&engine, MARAUDER), "{revision}");
    }
}
