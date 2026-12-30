use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn must_destroy_a_permanent_even_when_the_forest_is_optional() {
    let card = card_index("52b88034-bf0f-4d29-b776-40ce421f1107");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[index::SOL_RING, index::GRIZZLY_BEARS],
            &[card],
            &[],
        );
        let ring = lk::obj(&e, P1, index::SOL_RING);
        lk::float(&mut e, P0, &[(ManaColor::Green, 7)]);
        lk::cast_until_asked(&mut e, P0, card);
        let Pending::ChooseTargets {
            min, max, options, ..
        } = e.pending()
        else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(options, &[ring]);
        assert_eq!((*min, *max), (u32::from(revision >= 9), 1));
        lk::aim(&mut e, &[ring], &[]);
        lk::card_choice(&mut e);
        assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard);
        lk::choose(&mut e, &[]);
        lk::settle(&mut e);
    }
}
