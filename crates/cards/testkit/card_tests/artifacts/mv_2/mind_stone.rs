//! `cards/artifacts/mv_2/mind_stone.rs`, played (report 01a23d32).
//!
//! Mind Stone: "{T}: Add {C}." and "{1}, {T}, Sacrifice this artifact: Draw a
//! card."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn mind_stone() -> CardIndex {
    card_index("c97361b5-af16-4a7b-af85-a429dbaf4ad2")
}

/// Cast from hand it enters untapped and its mana ability is offered.
#[test]
fn mind_stone_enters_untapped_and_offers_its_mana_ability() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[mind_stone()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, mind_stone());
    pass_until(&mut engine, stack_is_empty);

    let stone = on_battlefield(&engine, p0, mind_stone()).expect("Mind Stone resolved");
    assert!(
        !engine
            .state()
            .object(stone)
            .expect("object")
            .status
            .contains(Status::TAPPED),
        "Mind Stone enters untapped"
    );
    let legal = priority_offer(&engine);
    assert!(
        legal.mana_abilities.contains(&stone) || legal.abilities.iter().any(|&(id, _)| id == stone),
        "its mana ability is offered: {legal:?}"
    );

    // And it really makes {C}.
    tap_mana_where(&mut engine, p0, |id| id == stone);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );
}
