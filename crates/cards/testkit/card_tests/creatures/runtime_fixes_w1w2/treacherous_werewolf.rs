//! `cards/creatures/jud/treacherous_werewolf.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn treacherous_werewolf() -> CardIndex {
    card_index("59681998-c395-4d37-a419-2a78cf894506")
}

/// Treacherous Werewolf ({2}{B} 2/2 Werewolf Minion):
/// "Threshold — As long as seven or more cards are in your graveyard, this
/// creature gets +2/+2 and has 'When this creature dies, you lose 4 life.'"
#[test]
fn treacherous_werewolf_without_threshold_deals_no_death_loss() {
    let mut e = lk::game(SEED, &[treacherous_werewolf()], &[], &[], &[index::SHOCK]);
    let ww = lk::obj(&e, lk::P0, treacherous_werewolf());
    seed_graveyard(&mut e, lk::P0, 6);

    // P1 casts Shock so P0 remains at exactly 6 cards in graveyard when SBAs kill Werewolf;
    // Werewolf itself becomes card #7, so CR 603.10a look-back sees no Threshold.
    assert_eq!(pt(&e, ww), (2, 2));
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, index::SHOCK, &[ww], &[]);

    assert!(in_graveyard(&e, lk::P0, treacherous_werewolf()).is_some());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        7
    );
    assert_eq!(lk::life(&e, lk::P0), 20);
}

#[test]
fn treacherous_werewolf_threshold_grants_stats_and_dies_life_loss() {
    let mut e = lk::game(
        SEED,
        &[treacherous_werewolf()],
        &[],
        &[index::SHOCK, index::SHOCK],
        &[],
    );
    let ww = lk::obj(&e, lk::P0, treacherous_werewolf());
    seed_graveyard(&mut e, lk::P0, 7);
    lk::to_step(&mut e, lk::P0, Step::CombatBegin);

    assert_eq!(pt(&e, ww), (4, 4));
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[ww], &[]);
    assert_eq!(lk::zone_of(&e, ww), Zone::Battlefield);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[ww], &[]);

    assert!(in_graveyard(&e, lk::P0, treacherous_werewolf()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 16);
}
