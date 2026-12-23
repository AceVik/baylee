//! "Choose target creature you control. Until end of turn, all damage that
//! would be dealt to you and creatures you control is dealt to the chosen
//! creature instead. When that creature dies this turn, put its counters on up
//! to one target creature you control and draw a card." (CR 614.9, 603.7c,
//! 608.2h)

use super::*;
use baylee_cards_dsl::{
    Amount, CounterDonor, CounterKind, DamageRecipients, DelayedDuration, DelayedTriggerWhen,
    Duration, Filter, Modifier, PlayerRel, TargetReq, TargetSpec, TriggerRemember, activated,
};

const TOOL: u32 = 99_965;
const HERO: u32 = 99_966;
const FRIEND: u32 = 99_967;

const GUARD: u32 = 0;
const BURN_YOU: u32 = 1;
const BURN_ALL: u32 = 2;
const FEED: u32 = 3;

const MINE: TargetSpec = TargetSpec::Object(&Filter::YOUR_CREATURE);

static HEROES: Filter = Filter::PowerAtLeast(3);

static TOOLS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[
            Effect::AddTempModifier {
                target: MINE,
                modifier: Modifier::RedirectDamageToAffected {
                    sources: &Filter::Any,
                    recipients: DamageRecipients::PlayersOrPermanents(
                        PlayerRel::You,
                        &Filter::YOUR_CREATURE,
                    ),
                    combat: None,
                },
                duration: Duration::UntilEndOfTurn,
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &baylee_cards_dsl::Trigger::Dies(&Filter::This),
                    watch: TriggerRemember::FirstTarget,
                    duration: DelayedDuration::OneShotThisTurn,
                },
                condition: None,
                targets: Some(TargetReq::up_to_one(MINE)),
                remember: TriggerRemember::None,
                effects: &[
                    Effect::PutAllCountersFrom {
                        donor: CounterDonor::Event,
                        target: MINE,
                    },
                    Effect::draw(1),
                ],
            },
        ],
        target = Some(MINE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamage {
            target: TargetSpec::Player(PlayerRel::You),
            amount: Amount::Fixed(2),
        }]
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamageEach {
            amount: Amount::Fixed(1),
            filter: &Filter::CREATURE,
        }]
    ),
    activated!(
        Cost::FREE,
        &[
            Effect::AddCounterFilter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2),
                filter: &HEROES,
            },
            Effect::AddCounterFilter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(1),
                filter: &HEROES,
            },
        ]
    ),
];

fn board(seed: u64) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(TOOL, face("Tool", "{0}", TypeSet::ARTIFACT), none, TOOLS),
        card(HERO, creature_face("Hero", "{1}{W}", 3, 4), none, &[]),
        card(FRIEND, creature_face("Friend", "{G}", 1, 9), none, &[]),
    ];
    let seats = [Seat::with(&[TOOL, HERO, FRIEND]), Seat::with(&[FRIEND])];
    let mut engine = bench_at(6, seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn uses(engine: &mut Bench, ability: u32) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    activate(engine, me(), tool, ability);
}

fn choose(engine: &mut Bench, objects: Vec<ObjectId>) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects,
                players: vec![],
            },
        )
        .expect("a legal choice");
}

fn friend_of(engine: &Bench, who: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, FRIEND)
        .into_iter()
        .find(|&id| engine.state().object(id).expect("a friend").controller == who)
        .expect("a friend")
}

fn damage_on(engine: &Bench, id: ObjectId) -> u32 {
    u32::from(engine.state().object(id).expect("a creature").damage)
}

fn counters_on(engine: &Bench, id: ObjectId) -> (u16, u16) {
    let counters = &engine.state().object(id).expect("a creature").counters;
    (
        counters.get(CounterKind::P1P1),
        counters.get(CounterKind::Charge),
    )
}

/// The hero with its counters, chosen to take everybody's damage.
fn guarded(seed: u64) -> (Bench, ObjectId) {
    let mut engine = board(seed);
    uses(&mut engine, FEED);
    settle(&mut engine, me());
    let hero = the(&engine, ZoneLocation::Battlefield, HERO);
    uses(&mut engine, GUARD);
    choose(&mut engine, vec![hero]);
    settle(&mut engine, me());
    (engine, hero)
}

#[test]
fn the_chosen_creature_takes_the_damage_and_leaves_its_counters() {
    let (mut engine, hero) = guarded(970);
    let (mine, theirs) = (friend_of(&engine, me()), friend_of(&engine, them()));
    let start = life(&engine, me());

    uses(&mut engine, BURN_YOU);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start, "the hero takes it");
    assert_eq!(damage_on(&engine, hero), 2);

    uses(&mut engine, BURN_ALL);
    settle(&mut engine, me());
    assert_eq!(damage_on(&engine, hero), 4, "its own and the friend's");
    assert_eq!(damage_on(&engine, mine), 0);
    assert_eq!(damage_on(&engine, theirs), 1, "not a creature you control");

    let hand = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
    let held = hand(&engine);
    uses(&mut engine, BURN_YOU);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    choose(&mut engine, vec![mine]);
    settle(&mut engine, me());
    assert_eq!(counters_on(&engine, mine), (2, 1), "every kind, as many");
    assert_eq!(hand(&engine), held + 1);

    uses(&mut engine, BURN_YOU);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start - 2, "it is gone");
}

#[test]
fn without_a_second_target_the_card_is_still_drawn() {
    let (mut engine, _) = guarded(971);
    let hand = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
    let held = hand(&engine);
    for _ in 0..3 {
        uses(&mut engine, BURN_YOU);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().zones.stack_is_empty()
        });
    }
    choose(&mut engine, vec![]);
    settle(&mut engine, me());
    assert_eq!(hand(&engine), held + 1);
}
