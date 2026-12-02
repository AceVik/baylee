#[allow(clippy::wildcard_imports)]
use super::*;

fn magus_of_the_vineyard() -> CardIndex {
    card_index("e6788809-6b34-4701-89af-b422ba35efb2")
}

#[test]
fn magus_of_the_vineyard_adds_two_green_to_each_players_first_main() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[magus_of_the_vineyard()])
        .start();
    keep_mulligans(&mut engine);

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().players[1]
            .mana_pool
            .available(ManaColor::Green),
        2
    );

    reach_their_main_phase(&mut engine, p0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        2
    );
}
