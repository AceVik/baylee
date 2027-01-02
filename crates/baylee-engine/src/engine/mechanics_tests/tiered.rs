//! Tiered (CR 702.183a): "choose one; as an additional cost to cast this
//! spell, pay the cost associated with that mode."

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{FaceRare, ManaCost, ModeCount, SpellMode, mana, mode};
use baylee_core::mana::ManaColor;

/// "{R}, tiered: {0} — gain 1 life; {2} — gain 3; {5} — gain 6", and plot
/// {1}.
const CURE: u32 = 9789;

static TIERS: &[SpellMode] = &[
    mode!(
        &[Effect::gain_life(1)],
        additional_cost = Some(mana!("{0}"))
    ),
    mode!(
        &[Effect::gain_life(3)],
        additional_cost = Some(mana!("{2}"))
    ),
    mode!(
        &[Effect::gain_life(6)],
        additional_cost = Some(mana!("{5}"))
    ),
];
static CURE_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: TIERS,
    choose: ModeCount::ONE,
}];

fn holding_it() -> (Bench, ObjectId) {
    let mut cure = face("Cure", "{R}", TypeSet::SORCERY);
    cure.rare = rare(FaceRare {
        plot: Some(ManaCost::parse("{1}")),
        ..FaceRare::NONE
    });
    let mut engine = bench_now(
        3_531,
        vec![card(CURE, cure, KeywordSet::EMPTY, CURE_ABILITIES)],
        [Seat::default().holding(&[CURE]), Seat::default()],
    );
    to_main(&mut engine, me());
    let card = the(&engine, ZoneLocation::Hand(me()), CURE);
    (engine, card)
}

fn offered(engine: &Bench) -> Vec<(CastModeKind, ManaCost)> {
    match engine.pending() {
        Pending::ChooseCastMode { options, .. } => {
            options.iter().map(|way| (way.kind, way.cost)).collect()
        }
        other => panic!("a mode is chosen: {other:?}"),
    }
}

/// Each way names its whole price, what nobody can pay is not offered, and
/// the chosen one is what the spell costs.
#[test]
fn a_mode_costs_what_stands_at_it() {
    let (mut engine, card) = holding_it();
    add_pool(&mut engine, me(), ManaColor::Red, 1);
    add_pool(&mut engine, me(), ManaColor::Colorless, 3);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    let ways = offered(&engine);
    assert_eq!(
        ways.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(),
        [CastModeKind::Mode(0), CastModeKind::Mode(1)]
    );
    assert_eq!(ways[1].1, mana!("{2}{R}"));
    let before = life(&engine, me());
    engine
        .apply(me(), PlayerAction::ChooseMode(1))
        .expect("the second tier");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 3);
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Colorless), 1);
    assert_eq!(pool.available(ManaColor::Red), 0);
}

/// Cast without paying its mana cost, it still costs what its mode does
/// (CR 118.9d).
#[test]
fn a_mode_is_paid_for_when_the_spell_is_free() {
    let (mut engine, card) = holding_it();
    add_pool(&mut engine, me(), ManaColor::Colorless, 1);
    engine
        .apply(
            me(),
            PlayerAction::ActivateAbility {
                source: card,
                ability_index: crate::choice::PLOT_CARD,
            },
        )
        .expect("plotted");
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    add_pool(&mut engine, me(), ManaColor::Colorless, 2);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    assert_eq!(
        offered(&engine),
        [
            (CastModeKind::Mode(0), ManaCost::ZERO),
            (CastModeKind::Mode(1), mana!("{2}")),
        ]
    );
    let before = life(&engine, me());
    engine
        .apply(me(), PlayerAction::ChooseMode(1))
        .expect("the second tier");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 3);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        0
    );
}
