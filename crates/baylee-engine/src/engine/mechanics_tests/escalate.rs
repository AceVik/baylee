//! Escalate (CR 702.120a): a modal spell's cost for each mode beyond the first.

use super::*;
use crate::casting::mode_set_cost;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{ModeCount, SpellMode, mode};
use baylee_core::mana::ManaColor;

const PLAIN: u32 = 9821;
const ALLIANCE: u32 = 9822;

const TWO: Option<baylee_core::mana::ManaCost> = Some(baylee_core::mana!("{2}"));
static MODES: &[SpellMode] = &[
    mode!(
        &[Effect::gain_life(1)],
        additional_cost = TWO,
        escalate = true
    ),
    mode!(
        &[Effect::gain_life(10)],
        additional_cost = TWO,
        escalate = true
    ),
    mode!(
        &[Effect::gain_life(100)],
        additional_cost = TWO,
        escalate = true
    ),
];
static ALLIANCE_AB: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: MODES,
    choose: ModeCount::ONE_OR_MORE,
}];

/// The pool holds {W} and `spare` more: the sets offered are those it pays.
fn offered(spare: u32) -> (Bench, Vec<(CastModeKind, String)>) {
    let cards = vec![
        card(
            PLAIN,
            face("Bystander", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            ALLIANCE,
            face("Alliance", "{W}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ALLIANCE_AB,
        ),
    ];
    let mut engine = bench(
        9_821,
        cards,
        [Seat::with(&[PLAIN]).holding(&[ALLIANCE]), Seat::default()],
    );
    to_main(&mut engine, me());
    add_pool(&mut engine, me(), ManaColor::White, 1);
    add_pool(&mut engine, me(), ManaColor::Colorless, spare);
    let spell = the(&engine, ZoneLocation::Hand(me()), ALLIANCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("castable");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("its modes: {:?}", engine.pending());
    };
    let ways = options
        .iter()
        .map(|o| (o.kind, o.cost.to_string()))
        .collect();
    (engine, ways)
}

#[test]
fn the_first_mode_is_free_and_each_further_one_costs() {
    let price = |set| mode_set_cost(baylee_core::mana!("{W}"), MODES, set).to_string();
    assert_eq!(price(0b010), "{W}");
    assert_eq!(price(0b110), "{2}{W}");
    assert_eq!(price(0b111), "{4}{W}");

    let (_, one) = offered(0);
    assert_eq!(one.len(), 3, "{one:?}");
    let (mut engine, ways) = offered(3);
    assert_eq!(ways.len(), 6, "three alone and three pairs: {ways:?}");
    assert!(
        ways.iter().all(|(kind, cost)| {
            let CastModeKind::Modes(set) = kind else {
                return false;
            };
            cost == if set.is_power_of_two() {
                "{W}"
            } else {
                "{2}{W}"
            }
        }),
        "{ways:?}"
    );
    let start = life(&engine, me());
    let index = ways
        .iter()
        .position(|(kind, _)| *kind == CastModeKind::Modes(0b101))
        .unwrap();
    engine.apply(me(), PlayerAction::ChooseMode(index)).unwrap();
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start + 101);
    assert_eq!(engine.state().players[0].mana_pool.total(), 1);
}
