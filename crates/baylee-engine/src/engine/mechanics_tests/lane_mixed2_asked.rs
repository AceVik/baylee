//! A card that asks about the turn so far is answered wherever on the card it
//! asks (`state::asked`), each alone at its table: another card that asks the
//! same would switch the record on for both.

use super::*;
use crate::state::asked::{Asked, Record};
use baylee_cards_dsl::{
    Amount, CopyCleanup, CounterKind, Filter, PlayerRel, StepKind, TargetReq, TargetSpec, Trigger,
    spell, triggered,
};
use baylee_core::preset::RULES_REVISION;

const CARD: u32 = 9960;
const BEAR: u32 = 9961;
/// An instant for {2} that gains its caster 1 life.
const TWO: u32 = 9962;

fn table(revision: u16, seed: u64, under_test: &'static CardDef, mine: &[u32]) -> Bench {
    static TWO_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::GainLife {
        amount: Amount::Fixed(1),
    }])];
    let cards = vec![
        under_test,
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            TWO,
            face("Two", "{2}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            TWO_ABILITIES,
        ),
    ];
    let mut engine = bench_at(
        revision,
        seed,
        cards,
        [Seat::with(mine).holding(&[TWO]), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

/// Casts the instant for the mana of two Forests.
fn cast_two(engine: &mut Bench) {
    for land in objects(engine, ZoneLocation::Battlefield, forest()) {
        engine
            .apply(me(), PlayerAction::ActivateManaAbility { source: land })
            .expect("a Forest for mana");
    }
    let two = the(engine, ZoneLocation::Hand(me()), TWO);
    engine
        .apply(me(), PlayerAction::CastSpell { card: two })
        .expect("two mana for it");
    settle(engine, me());
}

/// "At the beginning of combat on your turn, create X tokens that are copies of
/// another target creature you control, where X is one plus the number of
/// instant and sorcery spells you've cast this turn."
#[test]
fn copies_are_counted_by_the_spells_of_the_turn() {
    static COPIES: &[AbilityDef] = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You,
        },
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&Filter::CREATURE),
            controller: PlayerRel::You,
            amount: Amount::Plus {
                base: &Amount::SpellsCastMatchingThisTurn {
                    filter: &Filter::INSTANT_OR_SORCERY,
                    caster: PlayerRel::You,
                },
                offset: 1,
            },
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::None,
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let dancer = || {
        card(
            CARD,
            face("Dancer", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            COPIES,
        )
    };
    assert!(Asked::by(dancer()).has(Record::SpellsCast));
    for (seed, revision, copies) in [
        // COMPAT(rules_revision 6): an older game counted no spells here.
        (9960, RULES_REVISION - 1, 1),
        (9961, RULES_REVISION, 2),
    ] {
        let mut engine = table(revision, seed, dancer(), &[CARD, BEAR, forest(), forest()]);
        cast_two(&mut engine);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![bear],
                    players: Vec::new(),
                },
            )
            .expect("a creature");
        settle(&mut engine, me());
        let bears = engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter(|&&id| {
                engine
                    .state()
                    .object(id)
                    .is_some_and(|object| object.token.is_some())
            })
            .count();
        assert_eq!(bears, copies, "at rules revision {revision}");
    }
}

/// "Whenever you cast a spell, you get an amount of {E} equal to the amount of
/// mana spent to cast that spell."
#[test]
fn energy_is_counted_by_the_mana_spent() {
    static ENERGY: &[AbilityDef] = &[triggered!(
        Trigger::SpellCast(&Filter::ControlledByYou),
        &[Effect::Energy {
            who: PlayerRel::You,
            amount: Amount::EventManaSpentToCast,
        }]
    )];
    let conduit = card(
        CARD,
        face("Conduit", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ENERGY,
    );
    let mut engine = table(RULES_REVISION, 9962, conduit, &[CARD, forest(), forest()]);
    cast_two(&mut engine);
    assert_eq!(
        crate::eval::player_counter_count(engine.state(), me(), CounterKind::Energy),
        2,
        "two mana were spent"
    );
}

/// Every record that a game keeps only on request is one a card can ask for.
#[test]
fn every_switched_record_is_in_the_table() {
    let source = include_str!("../../state/per_turn.rs");
    let (_, body) = source
        .split_once("pub struct PerTurn {")
        .expect("the turn's records");
    let (body, _) = body.split_once("\n}").expect("its end");
    let switched = body
        .lines()
        .filter(|line| {
            [
                "PerTurnTracked<",
                "PerTurnTrackedFlag",
                "PerTurnExtraDraws",
                "PerTurnAttackedPlayers",
                "PerTurnCombatPhases",
            ]
            .iter()
            .any(|kind| line.contains(kind) && line.trim_start().starts_with("pub"))
        })
        .count();
    // Two of them are kept outside the turn's own records.
    assert_eq!(switched + 2, Record::ALL.len());
}
