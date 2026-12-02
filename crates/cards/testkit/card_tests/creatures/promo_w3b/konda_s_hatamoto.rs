//! `crates/cards/sets/2004/src/chk/konda_s_hatamoto.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn konda_s_hatamoto() -> CardIndex {
    card_index("6c076776-f497-4abf-ab06-f551768cffae")
}

/// Konda's Hatamoto ({1}{W} 1/2 Human Samurai):
/// "Bushido 1. As long as you control a legendary Samurai, this creature gets
/// +1/+2 and has vigilance."
#[test]
fn konda_s_hatamoto_gains_bonus_and_vigilance_with_your_legendary_samurai() {
    let mut e = lk::game(
        SEED,
        // Non-Samurai legendary does not qualify; opponent's legendary Samurai does not qualify.
        &[konda_s_hatamoto(), index::ISAMARU_HOUND_OF_KONDA],
        &[index::KONDA_LORD_OF_EIGANJO, index::GRIZZLY_BEARS],
        &[index::KONDA_LORD_OF_EIGANJO],
        &[],
    );
    let hatamoto = lk::obj(&e, lk::P0, konda_s_hatamoto());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    assert_eq!(pt(&e, hatamoto), (1, 2));
    assert!(!keywords(&e, hatamoto).contains(KeywordSet::VIGILANCE));

    // Cast our own legendary Samurai (Konda, Lord of Eiganjo) -> Hatamoto becomes 2/4 Vigilance.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 5)],
    );
    lk::cast_at(&mut e, lk::P0, index::KONDA_LORD_OF_EIGANJO, &[], &[]);

    assert_eq!(pt(&e, hatamoto), (2, 4));
    assert!(keywords(&e, hatamoto).contains(KeywordSet::VIGILANCE));

    // Attacks without tapping (Vigilance); blocked by 2/2 Bears -> Bushido 1 makes it 3/5.
    let offer = lk::attack(&mut e, &[hatamoto]);
    assert!(!lk::tapped(&e, hatamoto));
    assert!(lk::may_block(&offer, bears, hatamoto));
    lk::block(&mut e, &[(bears, hatamoto)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, hatamoto), Zone::Battlefield);
    assert_eq!(pt(&e, hatamoto), (3, 5));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(
        pt(&e, hatamoto),
        (2, 4),
        "Bushido 1 expires, static bonus stays"
    );
}
