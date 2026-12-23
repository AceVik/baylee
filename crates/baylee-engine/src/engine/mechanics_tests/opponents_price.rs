//! A price another player's ability asks for is not paid with permanents that
//! opponents can't make that player sacrifice.

use super::*;
use baylee_cards_dsl::{
    Amount, CostPart, Filter, Modifier, PlayerRel, PriceTogether, static_ability,
};

const PATRON: u32 = 99_840;
const HERON: u32 = 99_841;
const GOAT: u32 = 99_842;

/// "An opponent may sacrifice two creatures. If they don't, you gain 1 life."
static PATRONS: &[AbilityDef] = &[free(
    &[Effect::PlayerMayPayTogether(&PriceTogether {
        player: PlayerRel::EachOpponent,
        cost: Cost {
            mana: ManaCost::ZERO,
            parts: &[
                CostPart::Sacrifice(&Filter::CREATURE),
                CostPart::Sacrifice(&Filter::CREATURE),
            ],
        },
        paid: &[],
        unpaid: &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
    })],
    None,
)];
/// "Spells and abilities your opponents control can't cause you to sacrifice
/// permanents."
static HERONS: &[AbilityDef] = &[static_ability!(
    Filter::ControlledByYou,
    Modifier::CantBeSacrificed {
        opponents_only: true
    }
)];

/// Whether the opponent is asked, and my life once all is done.
fn after(theirs: &[u32]) -> (bool, i32) {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let goat = card(
        GOAT,
        creature_face("Goat", "{0}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench_now(
        840,
        vec![
            artifact(PATRON, "Patron", PATRONS),
            artifact(HERON, "Heron", HERONS),
            goat,
        ],
        [Seat::with(&[PATRON]), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    let patron = the(&engine, ZoneLocation::Battlefield, PATRON);
    activate(&mut engine, me(), patron, 0);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().zones.stack_is_empty()
    });
    let asked = matches!(engine.pending(), Pending::YesNo { player, .. } if *player == them());
    if asked {
        engine
            .apply(them(), PlayerAction::YesNo(false))
            .expect("declined");
        settle(&mut engine, me());
    }
    (asked, life(&engine, me()))
}

#[test]
fn a_protected_permanent_pays_no_opponents_price() {
    assert_eq!(after(&[GOAT, GOAT]), (true, 21));
    assert_eq!(after(&[GOAT, GOAT, HERON]), (false, 21));
}
