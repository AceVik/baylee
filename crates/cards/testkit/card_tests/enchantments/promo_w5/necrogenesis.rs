//! Tests for `Necrogenesis` (`ad08952a-bcae-41d6-8093-c18535dad7d5`).
use super::*;
use baylee_core::generated::subtypes;

fn necrogenesis() -> CardIndex {
    card_index("ad08952a-bcae-41d6-8093-c18535dad7d5")
}

#[test]
fn necrogenesis_exiles_creature_card_from_any_graveyard_for_saproling() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(536, swamp())
        .battlefield(0, &[necrogenesis(), forest(), forest()])
        .hand(0, &[mountain()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let noncreature = hand_to_graveyard(&mut engine, p0, mountain());
    let opp_creature = hand_to_graveyard(&mut engine, p1, grizzly_bears());

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, necrogenesis(), 0);
    let menu = target_menu(&engine);
    assert!(menu.contains(&opp_creature));
    assert!(!menu.contains(&noncreature));
    aim_at(&mut engine, p0, opp_creature);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_exile(&engine, p1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_none());
    let saprolings = w5_tokens(&engine, p0, subtypes::creature::SAPROLING);
    assert_eq!(saprolings.len(), 1);
    assert_eq!(pt(&engine, saprolings[0]), (1, 1));
}
