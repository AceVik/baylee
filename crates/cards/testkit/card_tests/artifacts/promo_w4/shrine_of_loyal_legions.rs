//! `cards/artifacts/.../shrine_of_loyal_legions.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shrine_of_loyal_legions() -> CardIndex {
    card_index("9696ad3d-2e17-4ab7-88ee-3c56a632b7a8")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

/// Gains a charge counter on your upkeep and whenever you cast a white spell,
/// then sacrifices for `{3}, {T}` to create that many 1/1 Myr artifact tokens.
#[test]
fn shrine_of_loyal_legions_charges_and_creates_myr_tokens_equal_to_charges() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                shrine_of_loyal_legions(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[plains()])
        .hand(0, &[benalish_hero()])
        .hand(1, &[benalish_hero()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shrine = on_battlefield(&engine, p0, shrine_of_loyal_legions()).expect("Shrine on board");

    // 1. Cast white spell (+1 charge).
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, benalish_hero());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);

    // 2. Opponent white spell does not charge your Shrine.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, benalish_hero());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);

    // 3. Your upkeep adds a third charge counter -> sacrifice makes three 1/1 artifact tokens.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 3);

    let three_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| three_lands.contains(&id));
    activate(&mut engine, p0, shrine_of_loyal_legions(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(shrine).unwrap().zone, Zone::Graveyard);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 3);
    for token in tokens {
        assert_eq!(pt(&engine, token), (1, 1));
        let t = types(&engine, token);
        assert!(t.contains(TypeSet::ARTIFACT) && t.contains(TypeSet::CREATURE));
    }
}
