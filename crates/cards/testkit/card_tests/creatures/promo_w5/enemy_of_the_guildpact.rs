//! `dis/enemy_of_the_guildpact.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn enemy_of_the_guildpact() -> CardIndex {
    card_index("e5cf7b75-b59b-4cac-bfd2-13e452457d74")
}

/// Protection from multicolored prevents multicolored blockers and multicolored
/// targeting spells, while monocolored blockers and spells still affect it.
#[test]
fn enemy_of_the_guildpact_has_protection_from_multicolored() {
    let mut e = lk::game(
        SEED,
        &[enemy_of_the_guildpact()],
        &[index::WATCHWOLF, grizzly_bears()],
        &[],
        &[index::LIGHTNING_HELIX, lightning_bolt()],
    );
    let enemy = lk::obj(&e, lk::P0, enemy_of_the_guildpact());
    let wolf = lk::obj(&e, lk::P1, index::WATCHWOLF);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Pass to P1 to test multicolored vs monocolored targeting.
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 2), (ManaColor::White, 1)],
    );
    cast_with_floating(&mut e, lk::P1, index::LIGHTNING_HELIX);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(
        !options.contains(&enemy),
        "multicolored spell cannot target Enemy of the Guildpact"
    );
    lk::aim(&mut e, &[], &[lk::P0]);
    lk::settle(&mut e);

    // Attack: Watchwolf cannot block, Grizzly Bears can.
    let offer = lk::attack(&mut e, &[enemy]);
    assert!(!lk::may_block(&offer, wolf, enemy));
    assert!(lk::may_block(&offer, bear, enemy));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Monocolored Lightning Bolt can target and destroy it.
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[enemy], &[]);
    assert_eq!(lk::zone_of(&e, enemy), Zone::Graveyard);
}
