//! Oketra's Monument behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn oketra_s_monument() -> CardIndex {
    card_index("0370afa0-07d3-4787-8a5b-10272cb3a486")
}

fn those_who_serve() -> CardIndex {
    card_index("0ee088dc-c7c7-4f7f-9d1f-be3d79550d95")
}

#[test]
fn oketras_monument_discounts_white_creatures_and_makes_warrior_on_creature_cast() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[oketra_s_monument(), plains(), swamp()])
        .hand(0, &[those_who_serve(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Those Who Serve ({2}{W}) costs {1}{W} with Oketra's Monument.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, those_who_serve());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, those_who_serve()).is_some());
    assert_eq!(tokens_of(&engine, p0).len(), 1);

    // Casting nonwhite creature (Ornithopter) also creates a 1/1 white Warrior with vigilance.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 2);
    let warrior = tokens[1];
    assert_eq!(pt(&engine, warrior), (1, 1));
    assert!(keywords(&engine, warrior).contains(KeywordSet::VIGILANCE));
    assert_eq!(
        engine
            .state()
            .object(warrior)
            .unwrap()
            .characteristics()
            .colors,
        baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::White])
    );
    assert!(
        engine
            .state()
            .object(warrior)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::WARRIOR)
    );
}
