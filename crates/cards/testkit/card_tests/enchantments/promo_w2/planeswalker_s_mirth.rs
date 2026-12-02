//! `cards/2001/src/pls/planeswalker_s_mirth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn planeswalker_s_mirth() -> CardIndex {
    card_index("cebc1e6d-ab14-4e54-9906-e8a7cf4c2043")
}

/// `Planeswalker's Mirth` ({2}{W}, Enchantment):
/// `{3}{W}`: Target opponent reveals a card at random from their hand and
/// you gain life equal to that card's mana value (works at instant speed).
#[test]
fn planeswalker_s_mirth_gains_life_equal_to_revealed_mana_value_at_instant_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, earth_elemental())
        .battlefield(
            0,
            &[
                planeswalker_s_mirth(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    // P1 holds only MV 5 Earth Elemental cards; activate at instant speed on P1's turn.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, planeswalker_s_mirth(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 25);
}
