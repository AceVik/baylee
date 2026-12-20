use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn locks_opponents_spells_and_permanents_only_on_its_controllers_turn() {
    let card = card_index("c749f23c-40c0-4159-b84c-a70cbb062c14");
    let mut e = kit::game_now(
        SEED,
        &[sol_ring()],
        &[sol_ring(), forest(), llanowar_elves()],
        &[card],
        &[lightning_bolt()],
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    assert!(kit::offered(&e, sol_ring(), P0, 0));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player: P1, .. })
    });
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P1, lightning_bolt()));
    assert!(!kit::offered(&e, sol_ring(), P1, 0));
    assert!(!kit::offered(&e, llanowar_elves(), P1, 0));
    assert!(!priority_offer(&e).mana_abilities.is_empty());
    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P1, lightning_bolt()));
    assert!(kit::offered(&e, sol_ring(), P1, 0));
    assert!(kit::offered(&e, llanowar_elves(), P1, 0));
}
