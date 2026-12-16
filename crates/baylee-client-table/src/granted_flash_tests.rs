//! The cast chooser under flash an effect grants (Sigarda's Aid: "You may
//! cast Aura and Equipment spells as though they had flash", CR 601.3b),
//! against a real engine.
//!
//! The view carries no grant by a filter, so the chooser timed a card's ways
//! by what it prints, and every way but the ordinary one with nothing at
//! all: Concealed Weapon beside Sigarda's Aid in an opponent's turn offered
//! its disguise, a face-down creature spell without flash, beside the
//! Equipment, and the engine refused it. The rows are now the ways the
//! engine names (`LegalActions::cast_ways`).

use super::*;
use crate::activation_payment_tests::{settle_stack, table_holding};
use crate::modesheet_tests::{cast, sync};
use baylee_engine::choice::{CastModeKind, Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_engine::turn::Step;
use baylee_gamehost::RegistryLookup;

const ME: PlayerId = PlayerId::new(0);

/// The id of the card named `name` in seat 0's hand.
fn in_hand(duel: &Duel, name: &str) -> ObjectId {
    duel.view
        .as_ref()
        .and_then(|view| view.hand.iter().find(|card| card.name == name))
        .map_or_else(|| panic!("{name} is in the hand"), |card| card.id)
}

/// Passes until seat 0 holds priority in the opponent's upkeep.
fn to_their_upkeep(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..200 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        if matches!(pending, Pending::Priority { .. })
            && player == ME
            && engine.state().turn.active != ME
            && engine.state().turn.step == Step::Upkeep
        {
            return;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            other => panic!("unexpected fixture question: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("the opponent's upkeep was not reached");
}

/// The ways the chooser offers for `card`, and the ways the engine names.
fn rows_and_ways(duel: &Duel, card: ObjectId) -> (Vec<CastModeKind>, Vec<CastModeKind>) {
    let view = duel.view.as_ref().expect("a view");
    let legal = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .expect("priority");
    let rows = crate::castmodes::reachable_modes(view, legal, card)
        .into_iter()
        .map(|mode| mode.kind)
        .collect();
    let ways = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == card)
        .map(|(_, way)| way.kind)
        .collect();
    (rows, ways)
}

/// Concealed Weapon over three Mountains with Sigarda's Aid out: in its own
/// main phase the chooser offers the Equipment and its disguise, as the
/// engine does; in the opponent's upkeep the engine names the Equipment
/// alone, and so does the chooser, so a click arms it without a chooser and
/// it resolves onto the battlefield there.
#[test]
fn a_flash_granted_equipment_is_offered_the_ways_the_engine_names() {
    let mut engine = table_holding(
        &["Sigarda's Aid", "Mountain", "Mountain", "Mountain"],
        &[],
        &["Concealed Weapon"],
    );
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let weapon = in_hand(&duel, "Concealed Weapon");

    let (rows, ways) = rows_and_ways(&duel, weapon);
    assert_eq!(
        rows,
        [CastModeKind::Normal, CastModeKind::Disguise],
        "in its own main phase, both"
    );
    assert!(
        ways.contains(&CastModeKind::Normal) && ways.contains(&CastModeKind::Disguise),
        "as the engine names them: {ways:?}"
    );

    to_their_upkeep(&mut engine);
    sync(&mut duel, &engine);
    assert!(
        duel.reachable.contains(&weapon),
        "the Equipment is reached for at instant speed"
    );
    let (rows, ways) = rows_and_ways(&duel, weapon);
    assert_eq!(
        ways,
        [CastModeKind::Normal],
        "the engine casts the Equipment with flash, and not its face-down creature"
    );
    assert_eq!(rows, ways, "the chooser offers what the engine names");

    input::activate_card(&mut duel, weapon);
    assert!(duel.cast_menu.is_none(), "one way: no chooser");
    assert!(
        matches!(
            duel.armed.as_ref().map(|armed| &armed.deed),
            Some(Deed::Run {
                then: RunEnd::Cast,
                ..
            })
        ),
        "the click arms the Equipment's cast"
    );
    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    settle_stack(&mut engine);
    sync(&mut duel, &engine);
    let view = duel.view.as_ref().expect("a view");
    assert!(
        view.battlefield_of(ME)
            .any(|o| o.name.as_str() == "Concealed Weapon"),
        "the Equipment stands face up in the opponent's upkeep"
    );
}
