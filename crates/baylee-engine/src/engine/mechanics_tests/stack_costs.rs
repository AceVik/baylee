//! Prices that exile a spell from the stack: one of the payer's (Nivmagus
//! Elemental), and the resolving spell itself beside cards named like it
//! (Dragon's Approach).

use super::*;
use baylee_cards_dsl::{
    Amount, CostFrom, CostPart, CostTo, CounterKind, Filter, MoveCost, PlayerRel, PriceTogether,
    cost,
};

const EATER: u32 = 99_760;
const BLESSING: u32 = 99_761;
const RELIC: u32 = 99_762;
const APPROACH: u32 = 99_763;

static INSTANT_SPELL: MoveCost = MoveCost {
    from: CostFrom::YourSpells,
    to: CostTo::Exile,
    filter: &Filter::INSTANT,
};
static EATS: &[AbilityDef] = &[paid(
    Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::MoveCard(&INSTANT_SPELL)],
    },
    &[Effect::AddCounter {
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(2),
    }],
    None,
)];
static BLESS: &[AbilityDef] = &[baylee_cards_dsl::spell!(&[Effect::GainLife {
    amount: Amount::Fixed(5),
}])];
static NAMESAKE: Filter = Filter::Named("Approach");
static APPROACHES: &[AbilityDef] = &[baylee_cards_dsl::spell!(&[
    Effect::GainLife {
        amount: Amount::Fixed(1),
    },
    Effect::PlayerMayPayTogether(&PriceTogether {
        player: PlayerRel::You,
        cost: cost!(ExileFromGraveyard(&NAMESAKE), ExileFromGraveyard(&NAMESAKE)),
        paid: &[
            Effect::ExileSource,
            Effect::GainLife {
                amount: Amount::Fixed(10),
            },
        ],
        unpaid: &[],
    }),
])];

fn board(hand: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let mut engine = bench(
        760,
        vec![
            card(EATER, creature_face("Eater", "{0}", 1, 2), none, EATS),
            card(
                BLESSING,
                face("Blessing", "{0}", TypeSet::INSTANT),
                none,
                BLESS,
            ),
            card(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), none, &[]),
            card(
                APPROACH,
                face("Approach", "{0}", TypeSet::SORCERY),
                none,
                APPROACHES,
            ),
        ],
        [Seat::with(&[EATER]).holding(hand), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    engine
}

fn cast(engine: &mut Bench, index: u32) -> ObjectId {
    let card = objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("a spell for nothing");
    card
}

/// The spell pays and won't resolve; only a spell the filter names can.
#[test]
fn a_spell_on_the_stack_pays() {
    let mut engine = board(&[BLESSING, RELIC]);
    let eater = the(&engine, ZoneLocation::Battlefield, EATER);
    let can = |engine: &Bench| offer(engine).1.abilities.contains(&(eater, 0));
    assert!(!can(&engine), "nothing on the stack");
    cast(&mut engine, RELIC);
    assert!(!can(&engine), "an artifact spell is none of them");
    settle(&mut engine, me());
    let blessing = cast(&mut engine, BLESSING);
    activate(&mut engine, me(), eater, 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which spell, not {:?}", engine.pending());
    };
    assert_eq!(options, [blessing]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![blessing],
            },
        )
        .expect("it pays");
    let zones = &engine.state().zones;
    assert_eq!(zones.list(ZoneLocation::Exile(me())), &[blessing]);
    assert!(!zones.list(ZoneLocation::Stack).contains(&blessing));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20, "it never resolved");
    let counters = &engine.state().object(eater).expect("in play").counters;
    assert_eq!(counters.get(CounterKind::P1P1), 2);
}

/// The resolving spell goes with the two others, or stays and is put into
/// the graveyard.
#[test]
fn a_resolving_spell_exiles_itself_with_two_others() {
    for pays in [true, false] {
        let mut engine = board(&[APPROACH, APPROACH, APPROACH]);
        for lying in 0..2 {
            cast(&mut engine, APPROACH);
            settle(&mut engine, me());
            assert_eq!(life(&engine, me()), 21 + lying, "too few to be asked");
        }
        let last = cast(&mut engine, APPROACH);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        engine
            .apply(me(), PlayerAction::YesNo(pays))
            .expect("an answer");
        if pays {
            let Pending::ChooseCards {
                options, min, max, ..
            } = engine.pending().clone()
            else {
                panic!("which cards, not {:?}", engine.pending());
            };
            assert_eq!((options.len(), min, max), (2, 2, 2));
            assert!(!options.contains(&last));
            engine
                .apply(me(), PlayerAction::ChooseObjects { objects: options })
                .expect("they pay");
        }
        settle(&mut engine, me());
        let there = |zone| objects(&engine, zone, APPROACH).len();
        let all = if pays { (3, 0) } else { (0, 3) };
        assert_eq!(
            (
                there(ZoneLocation::Exile(me())),
                there(ZoneLocation::Graveyard(me()))
            ),
            all
        );
        assert_eq!(life(&engine, me()), if pays { 33 } else { 23 });
    }
}
