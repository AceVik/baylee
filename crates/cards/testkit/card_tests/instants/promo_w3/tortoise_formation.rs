//! `cards/instants/mv_4/tortoise_formation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "a3bf84b3-b28a-4531-95d9-d2967ade670b"
fn tortoise_formation() -> CardIndex {
    card_index("a3bf84b3-b28a-4531-95d9-d2967ade670b")
}

/// Tortoise Formation (`{3}{U}`): creatures you control gain shroud until end
/// of turn (preventing targeting by spells), leaving opponent's creatures
/// targetable and expiring at end of turn.
#[test]
fn tortoise_formation_grants_shroud_to_your_creatures_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[tortoise_formation(), index::SHOCK, index::SHOCK],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut engine, P0, tortoise_formation());
    lk::settle(&mut engine);

    assert!(keywords(&engine, bears).contains(KeywordSet::SHROUD));
    assert!(keywords(&engine, lions).contains(KeywordSet::SHROUD));
    assert!(!keywords(&engine, giant).contains(KeywordSet::SHROUD));

    // Shock cannot target shrouded Bears or Lions, only unshrouded Hill Giant.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock targets, got {:?}", engine.pending());
    };
    assert!(!options.contains(&bears));
    assert!(!options.contains(&lions));
    assert!(options.contains(&giant));
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    // Next turn: shroud wears off and Grizzly Bears is targetable again.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert!(!keywords(&engine, bears).contains(KeywordSet::SHROUD));
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[bears], &[]);
    assert_eq!(lk::zone_of(&engine, bears), Zone::Graveyard);
}
