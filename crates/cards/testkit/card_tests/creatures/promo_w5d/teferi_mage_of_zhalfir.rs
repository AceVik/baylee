#[allow(clippy::wildcard_imports)]
use super::*;

fn teferi_mage_of_zhalfir() -> CardIndex {
    card_index("2b6cbd55-5adc-4a34-ac45-8531705a7ee1")
}

#[test]
fn teferi_grants_creature_cards_flash_and_locks_opponents_to_sorcery_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[teferi_mage_of_zhalfir(), forest(), forest()])
        .battlefield(1, &[mountain()])
        .hand(0, &[grizzly_bears()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let teferi = on_battlefield(&engine, p0, teferi_mage_of_zhalfir()).expect("Teferi out");
    let bear_card = in_hand(&engine, p0, grizzly_bears()).expect("Bear in hand");
    let bolt_card = in_hand(&engine, p1, lightning_bolt()).expect("Bolt in hand");
    assert!(keywords(&engine, teferi).contains(KeywordSet::FLASH));

    tap_all_mana(&mut engine, p1);
    assert!(priority_offer(&engine).castable.contains(&bolt_card));

    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(priority_offer(&engine).castable.contains(&bear_card));
    cast_with_floating(&mut engine, p0, grizzly_bears());
    engine.apply(p0, PlayerAction::PassPriority).unwrap();

    assert!(!priority_offer(&engine).castable.contains(&bolt_card));
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
}
