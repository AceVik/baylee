#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn neither_milled_card_leaves_the_graveyard_until_both_choices_are_in() {
    for (revision, waiting) in [(8, Zone::Hand), (RULES_REVISION, Zone::Graveyard)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[index::SLUDGE_TITAN, index::GRIZZLY_BEARS, swamp()],
            &[],
        );
        let bear = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        let land = lk::put_on_top(&mut e, P0, swamp());
        lk::float(&mut e, P0, &[(ManaColor::Green, 6)]);
        cast_with_floating(&mut e, P0, index::SLUDGE_TITAN);
        assert!(lk::card_choice(&mut e).1.contains(&bear));
        lk::choose(&mut e, &[bear]);
        assert!(lk::card_choice(&mut e).1.contains(&land));
        assert_eq!(lk::zone_of(&e, bear), waiting);
        lk::choose(&mut e, &[land]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Hand);
        assert_eq!(lk::zone_of(&e, land), Zone::Hand);
    }
}
