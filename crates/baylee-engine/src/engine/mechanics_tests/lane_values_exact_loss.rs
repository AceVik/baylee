//! "Whenever a source you control deals exactly 1 damage to you and whenever a
//! spell or ability you control causes you to lose exactly 1 life": one
//! ability for two events. Life lost with damage is the damage's doing (CR
//! 120.3a), life paid is that of the ability it pays for (CR 119.4), and how
//! often the ability has resolved this turn counts for both events.

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetSpec, Trigger, activated};
use baylee_cards_dsl::{cost, triggered};

const PACT: u32 = 99_960;
const TOOL: u32 = 99_961;
const BEAR: u32 = 99_962;

const ONE_DAMAGE: u32 = 0;
const TWO_DAMAGE: u32 = 1;
const ONE_LIFE: u32 = 2;
const TWO_LIFE: u32 = 3;
const ONE_LIFE_PAID: u32 = 4;
const TWO_LIFE_PAID: u32 = 5;
const EACH_BEAR_DEALS_ONE: u32 = 6;
const THEIR_ONE_LIFE: u32 = 7;
const ONE_DAMAGE_TO_THEM: u32 = 8;

const YOU: TargetSpec = TargetSpec::Player(PlayerRel::You);
const THEM: TargetSpec = TargetSpec::Player(PlayerRel::EachOpponent);
static BEARS: Filter = Filter::PowerAtMost(2);

const fn deal(amount: u32, target: TargetSpec) -> Effect {
    Effect::DealDamage {
        target,
        amount: Amount::Fixed(amount),
    }
}
const fn lose(amount: u32, target: PlayerRel) -> Effect {
    Effect::LoseLife {
        amount: Amount::Fixed(amount),
        target,
    }
}

static PACTS: &[AbilityDef] = &[triggered!(
    Trigger::AnyOf(&[
        Trigger::DealsExactDamageToPlayer {
            source: &Filter::ControlledByYou,
            player: PlayerRel::You,
            amount: 1,
        },
        Trigger::LosesExactLifeTo {
            who: PlayerRel::You,
            by: PlayerRel::You,
            amount: 1,
        },
    ]),
    &[
        Effect::gain_life(10),
        Effect::IfResolvedTimesThisTurn {
            times: 2,
            then: &[Effect::draw(1)],
        },
    ]
)];
static TOOLS: &[AbilityDef] = &[
    activated!(Cost::FREE, &[deal(1, YOU)]),
    activated!(Cost::FREE, &[deal(2, YOU)]),
    activated!(Cost::FREE, &[lose(1, PlayerRel::You)]),
    activated!(Cost::FREE, &[lose(2, PlayerRel::You)]),
    activated!(cost!(PayLife(1)), &[deal(1, THEM)]),
    activated!(cost!(PayLife(2)), &[deal(1, THEM)]),
    activated!(
        Cost::FREE,
        &[Effect::ForEachMatching {
            filter: &BEARS,
            effects: &[Effect::EventObjectDealsDamage {
                amount: Amount::Fixed(1),
                target: YOU,
            }],
        }]
    ),
    activated!(Cost::FREE, &[lose(1, PlayerRel::EachOpponent)]),
    activated!(Cost::FREE, &[deal(1, THEM)]),
];

fn board(seed: u64, mine: &[u32], theirs: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(PACT, face("Pact", "{B}", TypeSet::ENCHANTMENT), none, PACTS),
        card(TOOL, face("Tool", "{0}", TypeSet::ARTIFACT), none, TOOLS),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
    ];
    let seats = [Seat::with(mine), Seat::with(theirs)];
    let mut engine = bench_at(6, seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

/// Uses an ability of `who`'s tool and lets all it starts resolve: how my
/// life changed, and my hand.
fn after(engine: &mut Bench, who: PlayerId, ability: u32) -> (i32, usize) {
    let hand = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
    let before = (life(engine, me()), hand(engine));
    let tool = objects(engine, ZoneLocation::Battlefield, TOOL)
        .into_iter()
        .find(|&id| engine.state().object(id).expect("a tool").controller == who)
        .expect("their tool");
    activate(engine, who, tool, ability);
    settle(engine, me());
    (life(engine, me()) - before.0, hand(engine) - before.1)
}

#[test]
fn exactly_one_damage_triggers_once_though_a_life_is_lost_with_it() {
    let mut engine = board(960, &[PACT, TOOL], &[]);
    assert_eq!(after(&mut engine, me(), TWO_DAMAGE), (-2, 0), "not exactly");
    assert_eq!(after(&mut engine, me(), ONE_DAMAGE), (9, 0), "one trigger");
    assert_eq!(after(&mut engine, me(), ONE_DAMAGE_TO_THEM), (0, 0));
    assert_eq!(after(&mut engine, me(), ONE_DAMAGE), (9, 1), "the second");
    assert_eq!(after(&mut engine, me(), ONE_DAMAGE), (9, 0), "the third");
}

#[test]
fn each_source_deals_its_own_one_damage() {
    let mut engine = board(961, &[PACT, TOOL, BEAR, BEAR], &[]);
    let dealt = after(&mut engine, me(), EACH_BEAR_DEALS_ONE);
    assert_eq!(dealt, (18, 1), "two sources, two triggers");
}

#[test]
fn exactly_one_life_lost_to_your_own_ability_or_paid_for_it() {
    let mut engine = board(962, &[PACT, TOOL], &[]);
    assert_eq!(after(&mut engine, me(), TWO_LIFE), (-2, 0));
    assert_eq!(after(&mut engine, me(), TWO_LIFE_PAID), (-2, 0));
    assert_eq!(after(&mut engine, me(), THEIR_ONE_LIFE), (0, 0));
    assert_eq!(after(&mut engine, me(), ONE_LIFE), (9, 0));
    assert_eq!(
        after(&mut engine, me(), ONE_LIFE_PAID),
        (9, 1),
        "one ability for both events: this is its second time"
    );
}

#[test]
fn an_opponents_source_and_ability_do_not_count() {
    let mut engine = board(963, &[PACT, TOOL], &[TOOL]);
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("priority passes");
    assert_eq!(after(&mut engine, them(), THEIR_ONE_LIFE), (-1, 0));
}
