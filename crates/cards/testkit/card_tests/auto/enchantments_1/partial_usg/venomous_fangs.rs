use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;
use baylee_engine::event::{DamageTarget, GameEvent};

#[test]
fn venomous_fangs_destroys_a_creature_after_noncombat_damage() {
    let fangs = card_index("a1ee715e-bab5-4edc-89ba-610cf71bb048");
    let (aura_controller, fighter_controller) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[forest(), forest(), forest(), index::WALL_OF_STONE],
        &[forest(), grizzly_bears()],
        &[fangs],
        &[index::PREY_UPON],
    );
    let bears = lk::obj(&engine, fighter_controller, grizzly_bears());
    let wall = lk::obj(&engine, aura_controller, index::WALL_OF_STONE);
    cast_from_hand(&mut engine, aura_controller, fangs);
    aim_at(&mut engine, aura_controller, bears);
    kit::resolve_the_stack(&mut engine, |_, _| None);

    reach_their_main_phase(&mut engine, fighter_controller);
    let journal_before = engine.state().journal.entries().len();
    cast_from_hand(&mut engine, fighter_controller, index::PREY_UPON);
    aim_at(&mut engine, fighter_controller, bears);
    aim_at(&mut engine, fighter_controller, wall);
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert!(
        engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|entry| matches!(
                entry.event,
                GameEvent::DamageDealt {
                    source: Some(source),
                    target: DamageTarget::Object(target),
                    amount: 2,
                    is_combat: false,
                } if source == bears && target == wall
            ))
    );
    assert!(in_graveyard(&engine, aura_controller, index::WALL_OF_STONE).is_some());
    assert_eq!(
        on_battlefield(&engine, fighter_controller, grizzly_bears()),
        Some(bears)
    );
}
