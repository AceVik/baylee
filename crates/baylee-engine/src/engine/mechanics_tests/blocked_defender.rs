//! "Whenever this creature becomes blocked, defending player loses 3 life":
//! the event is about the blocker, and the defending player is the one the
//! creature attacks (CR 508.5), whoever else sits at the table.

use super::*;
use baylee_cards_dsl::{Amount, Filter, Modifier, PlayerRel, Trigger, static_ability, triggered};
use baylee_core::ids::Defender;

const AFFLICTER: u32 = 99_795;
const BEAR: u32 = 99_796;
const BANNER: u32 = 99_797;
const LENDER: u32 = 99_798;
const SLIPPER: u32 = 99_799;

static LOSE: &[Effect] = &[Effect::LoseLife {
    amount: Amount::Fixed(3),
    target: PlayerRel::DefendingPlayer,
}];
static OWN: &[AbilityDef] = &[triggered!(Trigger::BecomesBlocked, LOSE)];
static OF_YOURS: &[AbilityDef] = &[triggered!(
    Trigger::ControlledBecomesBlocked(&Filter::CREATURE),
    LOSE
)];

static LENT: &[AbilityDef] = &[static_ability!(
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
    Modifier::GrantTriggered {
        trigger: Trigger::BecomesBlocked,
        effects: LOSE,
        target: None
    }
)];
static ISNT_BLOCKED: &[AbilityDef] = &[triggered!(
    Trigger::AttacksAndIsntBlocked(&Filter::This),
    LOSE
)];

/// What each of three players loses when `me` attacks the third with the
/// creature `source` is about, blocked unless it is the one that profits
/// from nobody blocking.
fn lost_by(revision: u16, source: u32) -> [i32; 3] {
    let cards = vec![
        card(
            AFFLICTER,
            creature_face("Afflicter", "{2}", 2, 2),
            KeywordSet::EMPTY,
            OWN,
        ),
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            BANNER,
            face("Banner", "{2}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            OF_YOURS,
        ),
        card(
            LENDER,
            face("Lender", "{2}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            LENT,
        ),
        card(
            SLIPPER,
            creature_face("Slipper", "{2}", 0, 2),
            KeywordSet::EMPTY,
            ISNT_BLOCKED,
        ),
    ];
    let mine: Vec<u32> = match source {
        BANNER | LENDER => vec![BEAR, source],
        _ => vec![source],
    };
    let mut engine = bench(
        795,
        cards,
        [Seat::with(&mine), Seat::with(&[BEAR]), Seat::with(&[BEAR])],
    );
    engine.state.rules_revision = revision;
    let third = PlayerId::new(2);
    let attacker = mine
        .iter()
        .filter(|&&index| !matches!(index, BANNER | LENDER))
        .flat_map(|&index| objects(&engine, ZoneLocation::Battlefield, index))
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == me())
        })
        .expect("an attacker");
    let blocker = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == third)
        })
        .expect("a blocker");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(third))],
            },
        )
        .expect("the attack");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == third),
    );
    let before = [me(), them(), third].map(|seat| life(&engine, seat));
    engine
        .apply(
            third,
            PlayerAction::DeclareBlockers {
                blockers: if source == SLIPPER {
                    Vec::new()
                } else {
                    vec![(blocker, attacker)]
                },
            },
        )
        .expect("the block");
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::CombatEnd)
    });
    let after = [me(), them(), third].map(|seat| life(&engine, seat));
    [0, 1, 2].map(|seat| before[seat] - after[seat])
}

/// `COMPAT(rules_revision 6)`: below it nobody lost life at a table of three
/// where the ability is the attacker's own, printed or granted.
#[test]
fn the_attacked_player_loses_life_at_a_table_of_three() {
    for own in [AFFLICTER, LENDER] {
        assert_eq!(lost_by(6, own), [0, 0, 3], "{own}");
        assert_eq!(lost_by(5, own), [0, 0, 0], "{own} before");
    }
    // The events of another permanent's ability and of "isn't blocked" are
    // about the attacker, and were right all along.
    for attacker in [BANNER, SLIPPER] {
        assert_eq!(lost_by(6, attacker), [0, 0, 3], "{attacker}");
        assert_eq!(lost_by(5, attacker), [0, 0, 3], "{attacker} before");
    }
}
