//! Pillar of Origins behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pillar_of_origins() -> CardIndex {
    card_index("9e62f30d-3130-416e-b459-48b5f71f8be9")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn pillar_of_origins_adds_any_color_restricted_to_chosen_creature_type() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains()])
        .hand(
            0,
            &[
                pillar_of_origins(),
                benalish_hero(),
                swords_to_plowshares(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Pillar of Origins and choose Human.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, pillar_of_origins());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::HUMAN),
        )
        .expect("choose Human subtype");
    pass_until(&mut engine, stack_is_empty);

    // Tap for {G}: cannot spend to cast Llanowar Elves (non-Human Elf).
    activate(&mut engine, p0, pillar_of_origins(), 0);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .expect("choose Green mana");
    let elf_card = in_hand(&engine, p0, llanowar_elves()).expect("Elves in hand");
    assert!(
        engine
            .apply(p0, PlayerAction::CastSpell { card: elf_card })
            .is_err(),
        "restricted mana cannot cast non-Human creature"
    );

    // Next own turn: tap for {W} -> cannot cast noncreature Swords to Plowshares, can cast Human Benalish Hero.
    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, pillar_of_origins(), 0);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::White))
        .expect("choose White mana");

    let swords = in_hand(&engine, p0, swords_to_plowshares()).expect("Swords in hand");
    assert!(
        engine
            .apply(p0, PlayerAction::CastSpell { card: swords })
            .is_err(),
        "restricted mana cannot cast noncreature spell"
    );
    cast_with_floating(&mut engine, p0, benalish_hero());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, benalish_hero()).is_some());
}
