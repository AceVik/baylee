//! Tiered (CR 702.183a): "Choose one. As an additional cost to cast this
//! spell, pay the cost associated with that mode."

use super::*;
use crate::choice::CastModeKind;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::mode;
use baylee_cards_dsl::{Amount, Duration, Filter, ModeCount, SpellMode, TargetSpec};
use baylee_core::mana::ManaColor;

const TIERS: u32 = 99_760;
const BODY: u32 = 99_761;
const SUNKEN: u32 = 99_762;

const CREATURE: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)));

const fn pump(power: Amount, toughness: Amount) -> Effect {
    Effect::PumpTarget {
        power,
        toughness,
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }
}

/// "{0} — Target creature gets +2/+2", "{2} — Double target creature's power
/// and toughness" and "{3}{G} — Triple" them, until end of turn.
static MODES: &[SpellMode] = &[
    mode!(
        &[pump(Amount::Fixed(2), Amount::Fixed(2))],
        targets = CREATURE,
        additional_cost = Some(ManaCost::parse("{0}"))
    ),
    mode!(
        &[pump(Amount::TargetPower, Amount::TargetToughness)],
        targets = CREATURE,
        additional_cost = Some(ManaCost::parse("{2}"))
    ),
    mode!(
        &[pump(
            Amount::Times {
                base: &Amount::TargetPower,
                factor: 2,
            },
            Amount::Times {
                base: &Amount::TargetToughness,
                factor: 2,
            },
        )],
        targets = CREATURE,
        additional_cost = Some(ManaCost::parse("{3}{G}"))
    ),
];

fn board(seed: u64, green: u32) -> Bench {
    static ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: MODES,
    }];
    let cards = vec![
        card(
            TIERS,
            face("Three Tiers", "{G}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        card(
            BODY,
            creature_face("Tier Body", "{1}", 2, 3),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            SUNKEN,
            creature_face("Tier Sunken", "{1}", -1, 4),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(
        seed,
        cards,
        [
            Seat::with(&[BODY, SUNKEN]).holding(&[TIERS]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    engine.state.players[0]
        .mana_pool
        .add(ManaColor::Green, green);
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
    engine
}

/// The ways offered, and what each costs.
fn offered(engine: &mut Bench) -> Vec<(CastModeKind, ManaCost)> {
    let held = the(engine, ZoneLocation::Hand(me()), TIERS);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        panic!("a mode question, not {:?}", engine.pending())
    };
    options.iter().map(|o| (o.kind, o.cost)).collect()
}

/// Exactly one mode, each for the card's cost and its own, and only those
/// that can be paid for (CR 601.2f, 700.2h).
#[test]
fn a_tier_is_chosen_alone_and_paid_for() {
    let prices = ["{G}", "{2}{G}", "{3}{G}{G}"].map(ManaCost::parse);
    for (green, tiers) in [(3_u32, 2_usize), (5, 3)] {
        let mut engine = board(7601, green);
        let ways = offered(&mut engine);
        let wanted: Vec<_> = (0..tiers)
            .map(|i| (CastModeKind::Modes(1 << i), prices[i]))
            .collect();
        assert_eq!(ways, wanted, "with {green} mana");
    }
    // One that can be paid for is no question.
    for green in [1, 2] {
        let mut engine = board(7601, green);
        let held = the(&engine, ZoneLocation::Hand(me()), TIERS);
        engine
            .apply(me(), PlayerAction::CastSpell { card: held })
            .expect("the spell is offered");
        assert!(
            matches!(engine.pending(), Pending::ChooseTargets { .. }),
            "{:?}",
            engine.pending()
        );
    }
    let engine = board(7601, 0);
    assert!(
        !engine.compute_legal(me()).castable.contains(&the(
            &engine,
            ZoneLocation::Hand(me()),
            TIERS
        )),
        "the free tier still costs the card's own mana"
    );
}

/// The mana of the tier is spent, and tripling a power below zero takes twice
/// as much away again (CR 701.11b-c).
#[test]
fn the_dearest_tier_triples_what_is_there() {
    for (index, wanted) in [(BODY, (6, 9)), (SUNKEN, (-3, 12))] {
        let mut engine = board(7602, 6);
        let target = the(&engine, ZoneLocation::Battlefield, index);
        let ways = offered(&mut engine);
        let last = ways.len() - 1;
        engine.apply(me(), PlayerAction::ChooseMode(last)).unwrap();
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .unwrap();
        walk_until(&mut engine, |e| {
            e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. })
        });
        let body = engine.state().object(target).unwrap().characteristics();
        assert_eq!(
            (body.power, body.toughness),
            (Some(wanted.0), Some(wanted.1))
        );
        assert_eq!(
            engine.state().players[0]
                .mana_pool
                .available(ManaColor::Green),
            1,
            "five of six mana paid for it"
        );
    }
}
