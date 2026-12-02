//! `Feed the Clan` — `{1}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn feed_the_clan() -> CardIndex {
    card_index("f70f1f2e-7277-4bc9-b0bb-b44a1da2c62f")
}

/// Oracle: "You gain 5 life.
/// Ferocious — You gain 10 life instead if you control a creature with power 4 or greater."
#[test]
fn feed_the_clan_gains_five_without_ferocious_and_ten_with_ferocious() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Without Ferocious (even if opponent controls 6/4 Craw Wurm): +5 life.
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[feed_the_clan()])
        .battlefield(0, &[forest(), forest(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, feed_the_clan());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 25);

    // With Ferocious (you control 6/4 Craw Wurm): +10 life.
    let mut engine_f = Duel::new(SEED, forest())
        .hand(0, &[feed_the_clan()])
        .battlefield(0, &[forest(), forest(), index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine_f);
    reach_main_phase(&mut engine_f, p0);

    cast_from_hand(&mut engine_f, p0, feed_the_clan());
    pass_until(&mut engine_f, stack_is_empty);
    assert_eq!(life_of(&engine_f, p0), 30);
}
