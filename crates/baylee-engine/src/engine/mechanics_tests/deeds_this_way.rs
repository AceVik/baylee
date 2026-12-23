//! "This way" names what the instruction did (CR 608.2c), not what a rule
//! moved beside it and not what came of it instead.

use super::*;
use baylee_cards_dsl::{
    Amount, ExileUntil, Filter, PlayerRel, TargetSpec, ThisWay, TokenDef, Trigger, ZoneRef,
    triggered,
};
use baylee_core::generated::subtypes::enchantment;
use baylee_core::preset::RULES_REVISION;

const JAILER: u32 = 99_750;
const BEAR: u32 = 99_751;
const UMBRA: u32 = 99_752;
const WRATH: u32 = 99_753;
const WATCHER: u32 = 99_754;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const ONE_CREATURE: Option<TargetReq> = Some(TargetReq::one(CREATURE));
static A_LIFE_FOR_EACH: &[Effect] = &[Effect::GainLife {
    amount: Amount::RememberedCount,
}];

/// The Wrath's abilities, by index.
const ONE: u32 = 0;
const ALL_CREATURES: u32 = 1;
const EXILE_ALL: u32 = 2;
const EVERYTHING: u32 = 3;
const DAMAGE: u32 = 4;
static WRATHS: &[AbilityDef] = &[
    // "Destroy target creature. You gain 1 life for each permanent
    // destroyed this way", and so on.
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(CREATURE)],
            then: A_LIFE_FOR_EACH,
        }],
        ONE_CREATURE,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy_all(&Filter::CREATURE)],
            then: A_LIFE_FOR_EACH,
        }],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ExileAll {
                filter: &Filter::CREATURE,
                linked: false,
            }],
            then: A_LIFE_FOR_EACH,
        }],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy_all(&CREATURES_AND_ENCHANTMENTS)],
            then: A_LIFE_FOR_EACH,
        }],
        None,
    ),
    // "It deals 0 damage to each creature. You gain 1 life for each creature
    // dealt damage this way."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::DealDamageEach {
                amount: Amount::Fixed(0),
                filter: &Filter::CREATURE,
            }],
            then: A_LIFE_FOR_EACH,
        }],
        None,
    ),
    // "Destroy all creatures. For each creature destroyed this way, its
    // controller creates a token."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy_all(&Filter::CREATURE)],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::CreateTokensFor {
                    player: PlayerRel::ControllerOfEvent,
                    token: &CUB,
                    amount: Amount::Fixed(1),
                }],
            }],
        }],
        None,
    ),
    // "Destroy all creatures. Each player loses life equal to the number of
    // creatures they controlled that were destroyed this way."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy_all(&Filter::CREATURE)],
            then: &[Effect::LoseLife {
                amount: Amount::ThisWayBy {
                    what: ThisWay::Destroyed(&Filter::Any),
                    who: PlayerRel::Recipient,
                },
                target: PlayerRel::EachPlayer,
            }],
        }],
        None,
    ),
];
const TOKENS: u32 = 5;
const LIFE: u32 = 6;
static CUB: TokenDef = TokenDef {
    name: "Cub",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};
static CREATURES_AND_ENCHANTMENTS: Filter =
    Filter::Or(&[Filter::CREATURE, Filter::HasType(TypeSet::ENCHANTMENT)]);
/// "Exile target creature until this leaves the battlefield."
static JAILS: &[AbilityDef] = &[free(
    &[Effect::exile_until(
        CREATURE,
        ExileUntil::SourceLeavesBattlefield,
    )],
    ONE_CREATURE,
)];
static WARDS: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::AttachSelf { target: CREATURE }],
    targets = ONE_CREATURE
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(JAILER, creature_face("Jailer", "{0}", 1, 1), none, JAILS),
        card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
        card(
            UMBRA,
            FaceDef {
                subtypes: &[enchantment::AURA],
                ..face("Umbra", "{0}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::UMBRA_ARMOR,
            WARDS,
        ),
        card(WRATH, face("Wrath", "{0}", TypeSet::ARTIFACT), none, WRATHS),
        card(
            WATCHER,
            face("Watcher", "{0}", TypeSet::ARTIFACT),
            none,
            WATCHES,
        ),
    ]
}

/// "Whenever one or more creatures enter, you gain 1 life."
static WATCHES: &[AbilityDef] = &[triggered!(
    Trigger::ChangesZoneAll {
        origin: None,
        destination: Some(ZoneRef::Battlefield),
        filter: &Filter::CREATURE,
        exclude_self: true,
    },
    &[Effect::GainLife {
        amount: Amount::Fixed(1)
    }]
)];

fn board(revision: u16) -> Bench {
    let mine = Seat::with(&[JAILER, WRATH]).holding(&[UMBRA]);
    let mut engine = bench_at(revision, 750, cards(), [mine, Seat::with(&[BEAR])]);
    to_main(&mut engine, me());
    engine
}

fn at(engine: &mut Bench, target: ObjectId) {
    let objects = vec![target];
    let players = vec![];
    engine
        .apply(me(), PlayerAction::ChooseTargets { objects, players })
        .expect("a target it offered");
    settle(engine, me());
}

fn jail(engine: &mut Bench) {
    let jailer = the(engine, ZoneLocation::Battlefield, JAILER);
    let bear = the(engine, ZoneLocation::Battlefield, BEAR);
    activate(engine, me(), jailer, 0);
    at(engine, bear);
    assert_eq!(objects(engine, ZoneLocation::Battlefield, BEAR).len(), 0);
}

fn wrath(engine: &mut Bench, ability: u32, target: Option<ObjectId>) {
    let wrath = the(engine, ZoneLocation::Battlefield, WRATH);
    activate(engine, me(), wrath, ability);
    match target {
        Some(target) => at(engine, target),
        None => settle(engine, me()),
    }
}

/// CR 610.3: what comes back because its jailer left is no part of what the
/// spell did.
#[test]
fn what_returns_when_its_jailer_leaves_was_not_moved_this_way() {
    for (revision, counted) in [(5, 2), (RULES_REVISION, 1)] {
        let mut engine = board(revision);
        jail(&mut engine);
        let jailer = the(&engine, ZoneLocation::Battlefield, JAILER);
        wrath(&mut engine, ONE, Some(jailer));
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR).len(), 1);
        assert_eq!(life(&engine, me()), 20 + counted, "revision {revision}");

        let mut engine = board(revision);
        jail(&mut engine);
        wrath(&mut engine, EXILE_ALL, None);
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR).len(), 1);
        assert_eq!(life(&engine, me()), 20 + counted, "revision {revision}");
    }
}

/// CR 702.89a: the creature was not destroyed, and the Aura that saved it was
/// destroyed by its own ability. It counts where the spell destroys it too.
#[test]
fn an_aura_that_saves_its_host_was_not_destroyed_this_way() {
    for (revision, saved, all) in [(5, 1, 2), (RULES_REVISION, 0, 1)] {
        for (ability, gained) in [(ONE, saved), (ALL_CREATURES, all), (EVERYTHING, 2)] {
            let mut engine = board(revision);
            let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
            let umbra = the(&engine, ZoneLocation::Hand(me()), UMBRA);
            engine
                .apply(me(), PlayerAction::CastSpell { card: umbra })
                .expect("an Aura for nothing");
            at(&mut engine, bear);
            wrath(&mut engine, ability, (ability == ONE).then_some(bear));
            assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR).len(), 1);
            assert_eq!(
                life(&engine, me()),
                20 + gained,
                "revision {revision}, ability {ability}"
            );
        }
    }
}

/// Nothing destroyed and nothing dealt damage is nothing "this way".
#[test]
fn nothing_done_is_nothing_this_way() {
    let mut engine = board(RULES_REVISION);
    wrath(&mut engine, DAMAGE, None);
    assert_eq!(life(&engine, me()), 20);
}

/// Each token goes to whoever controlled the creature, all of them in the one
/// resolution, which "whenever one or more creatures enter" sees once.
#[test]
fn each_controller_gets_a_token_for_what_was_destroyed() {
    let mine = Seat::with(&[JAILER, BEAR, WRATH, WATCHER]);
    let theirs = Seat::with(&[BEAR]);
    let mut engine = bench_at(RULES_REVISION, 751, cards(), [mine, theirs]);
    to_main(&mut engine, me());
    wrath(&mut engine, TOKENS, None);
    let of = |player| {
        let on_the_battlefield = engine.state().zones.list(ZoneLocation::Battlefield);
        on_the_battlefield
            .iter()
            .filter_map(|id| engine.state().object(*id))
            .filter(|o| !o.is_card() && o.controller == player)
            .count()
    };
    assert_eq!((of(me()), of(them())), (2, 1));
    assert_eq!(life(&engine, me()), 21, "three tokens entered at once");
}

/// Each player loses life for their own creatures only.
#[test]
fn each_player_loses_life_for_their_own() {
    let mine = Seat::with(&[JAILER, BEAR, WRATH]);
    let theirs = Seat::with(&[BEAR]);
    let mut engine = bench_at(RULES_REVISION, 752, cards(), [mine, theirs]);
    to_main(&mut engine, me());
    wrath(&mut engine, LIFE, None);
    assert_eq!((life(&engine, me()), life(&engine, them())), (18, 19));
}
