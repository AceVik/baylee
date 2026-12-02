//! `cards/creatures/mrd/skyhunter_cub.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn skyhunter_cub() -> CardIndex {
    card_index("1e9ebdf3-306a-48e1-8096-6a1d289e108c")
}

/// Skyhunter Cub ({2}{W} 2/2 Cat Knight):
/// "As long as this creature is equipped, it gets +1/+1 and has flying."
#[test]
fn skyhunter_cub_gains_plus_one_and_flying_only_while_equipped() {
    let mut e = lk::game(
        SEED,
        &[skyhunter_cub(), index::BONESPLITTER],
        &[grizzly_bears()],
        &[index::DISENCHANT],
        &[],
    );
    let cub = lk::obj(&e, lk::P0, skyhunter_cub());
    let bone = lk::obj(&e, lk::P0, index::BONESPLITTER);
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, cub), (2, 2));
    assert!(!keywords(&e, cub).contains(KeywordSet::FLYING));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, index::BONESPLITTER, 0);
    lk::aim(&mut e, &[cub], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, cub), (5, 3));
    assert!(keywords(&e, cub).contains(KeywordSet::FLYING));

    let offer = lk::attack(&mut e, &[cub]);
    assert!(!lk::may_block(&offer, bears, cub));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, lk::P0, index::DISENCHANT, &[bone], &[]);

    assert_eq!(pt(&e, cub), (2, 2));
    assert!(!keywords(&e, cub).contains(KeywordSet::FLYING));
}
