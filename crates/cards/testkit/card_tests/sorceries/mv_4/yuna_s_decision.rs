#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_creature_stays_in_hand_until_the_land_has_been_chosen() {
    for (revision, waiting) in [(8, Zone::Battlefield), (RULES_REVISION, Zone::Hand)] {
        let spell = index::YUNA_S_DECISION;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRAY_OGRE],
            &[],
            &[spell, index::GRIZZLY_BEARS, swamp()],
            &[],
        );
        let ogre = lk::obj(&e, P0, index::GRAY_OGRE);
        let bear = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
        let land = in_hand(&e, P0, swamp()).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        lk::announce(&mut e, P0, spell, 0, 0, &[], &[]);
        assert!(lk::card_choice(&mut e).1.contains(&ogre));
        lk::choose(&mut e, &[ogre]);
        assert!(lk::card_choice(&mut e).1.contains(&bear));
        lk::choose(&mut e, &[bear]);
        assert!(lk::card_choice(&mut e).1.contains(&land));
        assert_eq!(lk::zone_of(&e, bear), waiting);
        lk::choose(&mut e, &[land]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
        assert_eq!(lk::zone_of(&e, land), Zone::Battlefield);
    }
}
