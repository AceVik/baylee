#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn targeting_a_creature_spell_draws_even_if_it_is_countered() {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::SURRAK_ELUSIVE_HUNTER],
            &[],
            &[index::GRIZZLY_BEARS],
            &[counterspell()],
        );
        let bear = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
        let before = lk::cards_in_hand(&e, P0);
        lk::cast_at(&mut e, P1, counterspell(), &[bear], &[]);
        assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
        assert_eq!(
            lk::cards_in_hand(&e, P0),
            before + usize::from(revision >= 9)
        );
    }
}
