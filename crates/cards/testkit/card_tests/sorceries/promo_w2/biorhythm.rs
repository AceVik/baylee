//! `Biorhythm` (`ONS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn biorhythm() -> CardIndex {
    card_index("447de961-106c-4189-83ce-ca63d487e1cd")
}

/// `Biorhythm` sets each player's life total to the number of creatures they
/// control, and a player controlling zero creatures loses immediately on SBA.
#[test]
fn biorhythm_sets_each_players_life_to_creature_count_and_kills_empty_board() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Both players control creatures -> life totals become 3 and 1.
    let mut alive = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[biorhythm()])
        .start();
    keep_mulligans(&mut alive);
    reach_main_phase(&mut alive, p0);

    cast_from_hand(&mut alive, p0, biorhythm());
    pass_until(&mut alive, |e| at_rest(e, p0));

    assert_eq!(life_of(&alive, p0), 3);
    assert_eq!(life_of(&alive, p1), 1);

    // Opponent controls 0 creatures -> opponent drops to 0 life and P0 wins.
    let mut lethal = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
            ],
        )
        .hand(0, &[biorhythm()])
        .start();
    keep_mulligans(&mut lethal);
    reach_main_phase(&mut lethal, p0);

    cast_from_hand(&mut lethal, p0, biorhythm());
    pass_until(&mut lethal, |e| matches!(e.pending(), Pending::GameOver(_)));

    assert_eq!(life_of(&lethal, p0), 1);
    assert_eq!(life_of(&lethal, p1), 0);
    let Pending::GameOver(result) = lethal.pending() else {
        unreachable!()
    };
    assert_eq!(result.winner, Some(baylee_engine::win::Victor::Player(p0)));
}
