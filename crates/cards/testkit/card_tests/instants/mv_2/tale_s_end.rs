//! `tale_s_end.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Activated ability, triggered ability, or legendary spell": of two spells
/// and an ability only the plain creature spell is out of reach.
#[test]
fn a_legendary_spell_or_any_ability_is_countered() {
    let end = card_index("8ebb6fe0-3ed1-4cc9-bcb1-5317de199efc");
    let (hound, lions) = (index::ISAMARU_HOUND_OF_KONDA, index::SAVANNAH_LIONS);
    for (what, reached) in [(hound, true), (lions, false)] {
        let mut e = lk::game_now(SEED, &[], &[], &[end, what], &[]);
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        cast_with_floating(&mut e, P0, what);
        let spell = e.state().zones.list(ZoneLocation::Stack)[0];
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        assert_eq!(lk::castable(&e, P0, end), reached);
        if reached {
            lk::cast_at(&mut e, P0, end, &[spell], &[]);
            assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
        }
    }
    let mut e = lk::game_now(SEED, &[index::PRODIGAL_SORCERER], &[], &[end], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    activate(&mut e, P0, index::PRODIGAL_SORCERER, 0);
    lk::aim(&mut e, &[], &[P1]);
    let ability = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::cast_at(&mut e, P0, end, &[ability], &[]);
    assert_eq!(lk::life(&e, P1), 20);
}
