//! `Effect::DelayedManaAmountAtNextMain` against a made-up card: the mana comes
//! at the beginning of the next main phase, and its amount is counted before.

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel};
use baylee_core::mana::ManaColor;

/// "{0}: At the beginning of your next main phase, add {C} for each creature
/// you control now."
const VESSEL: u32 = 99_829;
const DROP: u32 = 99_830;

static FILLS: &[AbilityDef] = &[free(
    &[Effect::DelayedManaAmountAtNextMain {
        color: ManaColor::Colorless,
        amount: Amount::ControlledCount {
            who: PlayerRel::You,
            filter: &Filter::CREATURE,
        },
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(
            VESSEL,
            face("Vessel", "{0}", TypeSet::ARTIFACT),
            none,
            FILLS,
        ),
        card(DROP, creature_face("Drop", "{0}", 1, 1), none, &[]),
    ]
}

#[test]
fn the_amount_is_counted_as_the_ability_resolves() {
    let seats = [Seat::with(&[VESSEL, DROP, DROP]), Seat::default()];
    let mut engine = bench(0xD409, cards(), seats);
    to_main(&mut engine, me());
    let vessel = the(&engine, ZoneLocation::Battlefield, VESSEL);
    activate(&mut engine, me(), vessel, 0);
    settle(&mut engine, me());
    let pool = |e: &Bench| e.state().players[0].mana_pool.total();
    assert_eq!(pool(&engine), 0, "not in this main phase");
    let drops = objects(&engine, ZoneLocation::Battlefield, DROP);
    move_to_graveyard(&mut engine, me(), drops[0]);
    walk_until(&mut engine, |e| {
        e.state().turn.phase == crate::turn::Phase::SecondMain
    });
    assert_eq!(pool(&engine), 2, "two were there when it was counted");
}
