//! How much mana a spell was cast for (`Filter::ManaFromSpentAtLeast` of
//! anything at all, `Filter::ManaSpentBelowManaValue`), how much damage a
//! creature that died was dealt, whether a player had another land enter,
//! and `Condition::EvolveFromEvent` written on a card's own trigger.

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayerRel, SpentManaSource, TargetSpec, Trigger, spell, triggered,
};

const WATCH: u32 = 99_800;
const FREE: u32 = 99_801;
const THREE: u32 = 99_802;
const FOUR: u32 = 99_803;
const BACK: u32 = 99_804;
const DEVICE: u32 = 99_805;
const BODY: u32 = 99_806;
const FIELD: u32 = 99_807;
const SMALL: u32 = 99_808;
const TALL: u32 = 99_809;

fn watcher(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        WATCH,
        face("Watcher", "{2}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

// ------------------------------------------------------------ mana spent

static FOUR_OR_MORE: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::ManaFromSpentAtLeast(SpentManaSource::Any, 4),
]);
static NOTHING: Filter = Filter::Not(&Filter::ManaFromSpentAtLeast(SpentManaSource::Any, 1));
static MANA_SPENT: &[AbilityDef] = &[
    triggered!(Trigger::SpellCast(&FOUR_OR_MORE), &[Effect::gain_life(1)]),
    triggered!(Trigger::SpellCast(&NOTHING), &[Effect::gain_life(10)]),
    triggered!(
        Trigger::SpellCast(&Filter::ManaSpentBelowManaValue),
        &[Effect::gain_life(100)]
    ),
];
static RITE: &[AbilityDef] = &[spell!(&[Effect::gain_life(0)])];

fn rite(index: u32, cost: &'static str, flashback: Option<&'static str>) -> &'static CardDef {
    card(
        index,
        FaceDef {
            flashback: flashback.map(baylee_core::mana::ManaCost::parse),
            ..face("Test rite", cost, TypeSet::SORCERY)
        },
        KeywordSet::EMPTY,
        RITE,
    )
}

/// Mana floats in a player's pool while they hold priority.
fn float(engine: &mut Bench, seat: PlayerId, color: baylee_core::mana::ManaColor, amount: u32) {
    engine.state.players[usize::from(seat.get())]
        .mana_pool
        .add(color, amount);
    engine.pending = Pending::Priority {
        player: seat,
        legal: Box::new(engine.compute_legal(seat)),
    };
}

/// Casts it with exactly `mana` in the pool, and gives what the watcher paid.
fn cast_for(engine: &mut Bench, from: ZoneLocation, index: u32, mana: u32) -> i32 {
    let before = life(engine, me());
    float(engine, me(), baylee_core::mana::ManaColor::Green, mana);
    let spell = objects(engine, from, index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .unwrap_or_else(|error| panic!("{error:?}"));
    settle(engine, me());
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    life(engine, me()) - before
}

#[test]
fn a_cast_trigger_asks_how_much_mana_was_spent() {
    let mut engine = bench_now(
        99_800,
        vec![
            watcher(MANA_SPENT),
            rite(FREE, "{0}", None),
            rite(THREE, "{2}{G}", None),
            rite(FOUR, "{3}{G}", None),
            rite(BACK, "{3}{G}", Some("{1}")),
        ],
        [
            Seat::with(&[WATCH]).holding(&[FREE, THREE, FOUR, BACK]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let hand = ZoneLocation::Hand(me());
    assert_eq!(
        cast_for(&mut engine, hand, FREE, 0),
        10,
        "nothing for nothing"
    );
    assert_eq!(
        cast_for(&mut engine, hand, THREE, 3),
        0,
        "three is not four"
    );
    assert_eq!(cast_for(&mut engine, hand, FOUR, 4), 1);
    assert_eq!(cast_for(&mut engine, hand, BACK, 4), 1);
    let graveyard = ZoneLocation::Graveyard(me());
    assert_eq!(
        cast_for(&mut engine, graveyard, BACK, 1),
        100,
        "one mana for a mana value of four"
    );
}

#[test]
fn a_spell_somebody_else_casts_is_asked_about_its_own_payment() {
    let mut engine = bench_now(
        99_801,
        vec![watcher(MANA_SPENT), rite(FOUR, "{3}{G}", None)],
        [Seat::with(&[WATCH]), Seat::default().holding(&[FOUR])],
    );
    to_main(&mut engine, them());
    float(&mut engine, them(), baylee_core::mana::ManaColor::Green, 4);
    let spell = objects(&engine, ZoneLocation::Hand(them()), FOUR)[0];
    engine
        .apply(them(), PlayerAction::CastSpell { card: spell })
        .expect("four mana pay for it");
    settle(&mut engine, them());
    assert_eq!(life(&engine, me()), 20, "only what you cast counts");
}

// ------------------------------------------------- damage it was dealt

static DIES_HURT: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::This),
    &[Effect::gain_life(5)],
    condition = Some(Condition::ObjectMatches {
        what: &TargetSpec::EventObject,
        filter: &Filter::DealtDamageThisTurnAtLeast(4),
    })
)];
const ONE_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static HURTS: &[AbilityDef] = &[
    free(
        &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: ONE_CREATURE,
        }],
        Some(TargetReq::one(ONE_CREATURE)),
    ),
    free(
        &[Effect::destroy(ONE_CREATURE)],
        Some(TargetReq::one(ONE_CREATURE)),
    ),
];

#[test]
fn a_creature_that_died_was_dealt_so_much_damage_this_turn() {
    // What is done to a 5/5 one after another, and whether it was enough.
    for (steps, paid) in [(&[0, 0][..], 5), (&[0, 1], 0), (&[1], 0)] {
        let mut engine = bench_now(
            99_802,
            vec![
                card(
                    DEVICE,
                    face("Test device", "{0}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    HURTS,
                ),
                card(
                    BODY,
                    creature_face("Test body", "{0}", 5, 5),
                    KeywordSet::EMPTY,
                    DIES_HURT,
                ),
            ],
            [Seat::with(&[DEVICE, BODY]), Seat::default()],
        );
        to_main(&mut engine, me());
        let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
        let body = the(&engine, ZoneLocation::Battlefield, BODY);
        for &step in steps {
            activate(&mut engine, me(), device, step);
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![body],
                        players: vec![],
                    },
                )
                .expect("a legal target");
            settle(&mut engine, me());
        }
        assert!(objects(&engine, ZoneLocation::Battlefield, BODY).is_empty());
        assert_eq!(life(&engine, me()), 20 + paid, "{steps:?}");
    }
}

// ------------------------------------------------------- another land

static ANOTHER_LAND: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::HasType(TypeSet::LAND)),
    &[Effect::LoseLife {
        amount: Amount::Fixed(3),
        target: PlayerRel::ControllerOfEvent,
    }],
    condition = Some(Condition::ObjectMatches {
        what: &TargetSpec::EventObject,
        filter: &Filter::ControllerHadEnterThisTurn {
            filter: &Filter::HasType(TypeSet::LAND),
            at_least: 2,
        },
    })
)];

fn enters(engine: &mut Bench, seat: PlayerId, index: u32) {
    let object = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .state
        .move_object(
            object,
            ZoneLocation::Battlefield,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("it can enter");
    let asked = match engine.pending() {
        Pending::Priority { player, .. } => *player,
        other => panic!("{other:?}"),
    };
    engine
        .apply(asked, PlayerAction::PassPriority)
        .expect("priority can be passed");
    settle(engine, asked);
}

#[test]
fn another_land_is_one_the_same_player_had_enter_this_turn() {
    let field = card(
        FIELD,
        face("Test field", "", TypeSet::LAND),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench_now(
        99_803,
        vec![watcher(ANOTHER_LAND), field],
        [
            Seat::with(&[WATCH]).holding(&[FIELD]),
            Seat::default().holding(&[FIELD; 4]),
        ],
    );
    to_main(&mut engine, me());
    let lives = |engine: &Bench| (life(engine, me()), life(engine, them()));
    enters(&mut engine, me(), FIELD);
    enters(&mut engine, them(), FIELD);
    assert_eq!(lives(&engine), (20, 20), "one each on one turn");
    to_main(&mut engine, them());
    enters(&mut engine, them(), FIELD);
    assert_eq!(lives(&engine), (20, 20), "the first of another turn");
    enters(&mut engine, them(), FIELD);
    assert_eq!(lives(&engine), (20, 17), "the second");
    enters(&mut engine, them(), FIELD);
    assert_eq!(lives(&engine), (20, 14), "and the third");
}

// ------------------------------------------------------------- evolve

static YOUR_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]);
static GROWS: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&YOUR_CREATURE),
    &[Effect::gain_life(1)],
    condition = Some(Condition::EvolveFromEvent)
)];

#[test]
fn greater_power_or_greater_toughness_than_this_creature() {
    for (index, grows) in [(SMALL, false), (TALL, true)] {
        let mut engine = bench_now(
            99_805,
            vec![
                card(
                    BODY,
                    creature_face("Test rookie", "{0}", 2, 2),
                    KeywordSet::EMPTY,
                    GROWS,
                ),
                card(
                    SMALL,
                    creature_face("Test equal", "{0}", 2, 2),
                    KeywordSet::EMPTY,
                    &[],
                ),
                card(
                    TALL,
                    creature_face("Test tall", "{0}", 0, 3),
                    KeywordSet::EMPTY,
                    &[],
                ),
            ],
            [Seat::with(&[BODY]).holding(&[SMALL, TALL]), Seat::default()],
        );
        to_main(&mut engine, me());
        let spell = objects(&engine, ZoneLocation::Hand(me()), index)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .expect("it costs nothing");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + i32::from(grows), "card {index}");
    }
}

static UNCOLORED: Filter = Filter::Not(&Filter::ManaFromSpentAtLeast(SpentManaSource::Colored, 1));
static DULL: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&UNCOLORED),
    &[Effect::gain_life(1)]
)];

#[test]
fn colorless_mana_is_not_colored() {
    use baylee_core::mana::ManaColor;
    let mut engine = bench_now(
        99_809,
        vec![watcher(DULL), rite(THREE, "{3}", None)],
        [
            Seat::with(&[WATCH]).holding(&[THREE, THREE, THREE]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    for (green, colorless, gained) in [(0, 3, 1), (1, 2, 0), (3, 0, 0)] {
        let before = life(&engine, me());
        float(&mut engine, me(), ManaColor::Green, green);
        float(&mut engine, me(), ManaColor::Colorless, colorless);
        let spell = objects(&engine, ZoneLocation::Hand(me()), THREE)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .unwrap_or_else(|error| panic!("{error:?}"));
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, gained, "{green} green");
    }
}
