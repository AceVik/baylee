//! A price of several objects at once, paid while an ability resolves
//! (`Effect::PlayerMayPayTogether`).

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, PriceTogether, Trigger, cost, triggered};

const LORD: u32 = 99_790;
const GOAT: u32 = 99_791;

static LORDS: &[AbilityDef] = &[
    // "Sacrifice this unless you sacrifice three creatures, pay 3 life and
    // have an opponent draw a card."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: cost!(
                Sacrifice(&Filter::YOUR_CREATURE),
                Sacrifice(&Filter::YOUR_CREATURE),
                Sacrifice(&Filter::YOUR_CREATURE),
                PayLife(3)
            ),
            paid: &[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Opponent,
            }],
            unpaid: &[Effect::SacrificeSelf],
        })],
        None,
    ),
    // "You may have an opponent draw a card. If you do, you gain 2 life."
    free(
        &[Effect::PlayerMayPayTogether(&PriceTogether {
            player: PlayerRel::You,
            cost: Cost::FREE,
            paid: &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::Opponent,
                },
                Effect::GainLife {
                    amount: Amount::Fixed(2),
                },
            ],
            unpaid: &[],
        })],
        None,
    ),
];
/// "Whenever another creature dies, you gain 1 life."
static GOATS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::ANOTHER_CREATURE),
    &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }]
)];

/// The Lord and `goats` Goats of mine at `life`.
fn board(goats: usize, life: i32) -> Bench {
    let mut mine = vec![LORD];
    mine.extend(std::iter::repeat_n(GOAT, goats));
    let mut engine = bench_at(
        baylee_core::preset::RULES_REVISION,
        790,
        vec![
            card(
                LORD,
                face("Lord", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                LORDS,
            ),
            card(
                GOAT,
                creature_face("Goat", "{0}", 1, 1),
                KeywordSet::EMPTY,
                GOATS,
            ),
        ],
        [Seat::with(&mine).at(life), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    engine
}

/// Activates the Lord's ability and answers whether the price is paid;
/// `None` when nothing is asked.
#[track_caller]
fn ask(engine: &mut Bench, index: u32, yes: bool) -> Option<()> {
    let lord = the(engine, ZoneLocation::Battlefield, LORD);
    activate(engine, me(), lord, index);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
            || (e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. }))
    });
    let Pending::YesNo { player, .. } = engine.pending() else {
        return None;
    };
    assert_eq!(*player, me());
    engine
        .apply(me(), PlayerAction::YesNo(yes))
        .expect("an answer");
    Some(())
}

fn hand_of(engine: &Bench, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// Three creatures go at once, so each sees the other two die (CR 603.10a);
/// the life and the draw go with them, and the Lord stays.
#[test]
fn everything_is_paid_at_once() {
    let mut engine = board(4, 20);
    let goats = objects(&engine, ZoneLocation::Battlefield, GOAT);
    let drawn = hand_of(&engine, them());
    assert!(ask(&mut engine, 0, true).is_some());
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("the creatures are asked for: {:?}", engine.pending())
    };
    assert_eq!((options.len(), min, max), (4, 3, 3));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: goats[..3].to_vec(),
            },
        )
        .expect("three creatures pay");
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, GOAT).len(), 1);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, LORD).len(), 1);
    // Three dying Goats see two others each, the fourth sees three.
    assert_eq!(life(&engine, me()), 20 - 3 + 3 * 2 + 3);
    assert_eq!(hand_of(&engine, them()), drawn + 1);
}

/// Declined, nothing is paid and the Lord goes.
#[test]
fn a_declined_price_costs_nothing() {
    let mut engine = board(3, 20);
    assert!(ask(&mut engine, 0, false).is_some());
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, GOAT).len(), 3);
    assert!(objects(&engine, ZoneLocation::Battlefield, LORD).is_empty());
    assert_eq!(life(&engine, me()), 20);
}

/// Too few creatures, or too little life, and the player is not asked
/// (CR 118.3).
#[test]
fn a_price_out_of_reach_is_not_asked() {
    for (goats, life) in [(2, 20), (3, 2)] {
        let mut engine = board(goats, life);
        assert!(ask(&mut engine, 0, true).is_none());
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, GOAT).len(),
            goats
        );
        assert!(objects(&engine, ZoneLocation::Battlefield, LORD).is_empty());
    }
}

/// A price that is only another player's draw.
#[test]
fn another_players_draw_alone_is_a_price() {
    let mut engine = board(0, 20);
    let drawn = hand_of(&engine, them());
    assert!(ask(&mut engine, 1, true).is_some());
    settle(&mut engine, me());
    assert_eq!(hand_of(&engine, them()), drawn + 1);
    assert_eq!(life(&engine, me()), 22);
    assert!(ask(&mut engine, 1, false).is_some());
    settle(&mut engine, me());
    assert_eq!(hand_of(&engine, them()), drawn + 1);
    assert_eq!(life(&engine, me()), 22);
}
