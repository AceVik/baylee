//! `cards/instants/promo_w2b/moonlace.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn moonlace() -> CardIndex {
    card_index("52d4dc8a-2799-4b4e-9c20-f14bb75c2279")
}

#[test]
fn moonlace_turns_permanent_or_stack_spell_colorless_indefinitely() {
    let mut engine = lk::game(
        SEED,
        &[gray_ogre()],
        &[index::SILVER_KNIGHT],
        &[moonlace(), moonlace(), shock()],
        &[],
    );
    let ogre = lk::obj(&engine, lk::P0, gray_ogre());
    let knight = lk::obj(&engine, lk::P1, index::SILVER_KNIGHT);

    // Moonlace Gray Ogre on battlefield -> colorless forever, so Silver Knight (pro red) can block it.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, lk::P0, moonlace(), &[ogre], &[]);
    assert!(
        engine
            .state()
            .object(ogre)
            .unwrap()
            .characteristics()
            .colors
            .is_empty()
    );

    let offer = lk::attack(&mut engine, &[ogre]);
    assert!(lk::may_block(&offer, knight, ogre));
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert!(
        engine
            .state()
            .object(ogre)
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "Indefinitely persists across turns"
    );

    // Moonlace a red spell (Shock) on the stack -> becomes colorless on the stack and kills Silver Knight.
    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut engine, lk::P0, shock());
    lk::aim(&mut engine, &[], &[lk::P1]);
    let shock_spell = on_stack(&engine, shock()).unwrap();
    assert!(
        !engine
            .state()
            .object(shock_spell)
            .unwrap()
            .characteristics()
            .colors
            .is_empty()
    );
    cast_with_floating(&mut engine, lk::P0, moonlace());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected spell/permanent target choice");
    };
    assert!(options.contains(&shock_spell) && options.contains(&ogre));
    lk::aim(&mut engine, &[shock_spell], &[]);
    pass_until(&mut engine, |e| on_stack(e, moonlace()).is_none());
    assert!(
        engine
            .state()
            .object(shock_spell)
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "targeted spell on stack became colorless"
    );
    lk::settle(&mut engine);
}
