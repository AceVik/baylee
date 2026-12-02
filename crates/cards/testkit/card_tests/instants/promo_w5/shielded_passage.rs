//! `sets/2013/src/gtc/shielded_passage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn shielded_passage() -> CardIndex {
    card_index("a6933789-bb4f-4d45-975e-402b8e0b0e68")
}

/// Shielded Passage (`a6933789-bb4f-4d45-975e-402b8e0b0e68`) — {W} Instant:
/// "Prevent all damage that would be dealt to target creature this turn."
#[test]
fn shielded_passage_prevents_both_spell_and_combat_damage_to_target_creature() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[shielded_passage(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, shielded_passage(), &[bears], &[]);

    // Noncombat damage from Lightning Bolt is prevented.
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, bears), 0);

    // Combat damage from blocking Hill Giant is also prevented, while Bears damages Giant.
    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(giant, bears)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, bears), 0);
    assert_eq!(lk::damage_on(&e, giant), 2);
}
