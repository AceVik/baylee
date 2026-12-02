//! Heraldic Banner behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn heraldic_banner() -> CardIndex {
    card_index("3525e263-e29a-49bf-a29f-fb3ce43bbd33")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn heraldic_banner_pumps_chosen_color_creatures_and_adds_chosen_mana() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                benalish_hero(),
                llanowar_elves(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[heraldic_banner()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");
    assert_eq!(pt(&engine, hero), (1, 1));

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, heraldic_banner());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::White))
        .expect("choose White");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hero), (2, 1), "white creature gets +1/+0");
    assert_eq!(pt(&engine, elf), (1, 1), "nonwhite creature unchanged");

    activate(&mut engine, p0, heraldic_banner(), 1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::White),
        1
    );
    assert_eq!(engine.state().players[0].mana_pool.total(), 1);
}
