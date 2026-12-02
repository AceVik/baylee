//! `cards/2000/src/inv/pure_reflection.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pure_reflection() -> CardIndex {
    card_index("fee53820-a17c-4f34-9971-581bf8e12fd6")
}

/// `Pure Reflection` ({2}{W}, Enchantment):
/// Whenever any player casts a creature spell, all existing Reflections are
/// destroyed and that player creates an X/X white Reflection token for X equal
/// to the spell's mana value.
#[test]
fn pure_reflection_replaces_existing_reflection_with_mv_sized_token_for_caster() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                pure_reflection(),
                forest(),
                forest(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[mountain(), mountain(), mountain()])
        .hand(0, &[grizzly_bears(), earth_elemental()])
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 casts MV 2 Grizzly Bears -> creates a 2/2 Reflection token.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);

    let p0_tokens = tokens_of(&engine, p0);
    assert_eq!(p0_tokens.len(), 1);
    assert_eq!(pt(&engine, p0_tokens[0]), (2, 2));

    // P1 casts MV 3 Gray Ogre -> destroys P0's 2/2 Reflection and creates a 3/3 Reflection for P1.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, gray_ogre());
    pass_until(&mut engine, stack_is_empty);

    assert!(tokens_of(&engine, p0).is_empty());
    let p1_tokens = tokens_of(&engine, p1);
    assert_eq!(p1_tokens.len(), 1);
    assert_eq!(pt(&engine, p1_tokens[0]), (3, 3));

    // P0 casts MV 5 Earth Elemental -> destroys P1's 3/3 Reflection and creates a 5/5 Reflection for P0.
    reach_their_main_phase(&mut engine, p0);
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| mountains.contains(&id));
    cast_with_floating(&mut engine, p0, earth_elemental());
    pass_until(&mut engine, stack_is_empty);

    assert!(tokens_of(&engine, p1).is_empty());
    let p0_tokens_now = tokens_of(&engine, p0);
    assert_eq!(p0_tokens_now.len(), 1);
    assert_eq!(pt(&engine, p0_tokens_now[0]), (5, 5));
}
