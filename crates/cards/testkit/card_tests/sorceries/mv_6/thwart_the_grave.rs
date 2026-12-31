#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn the_rogue_cannot_copy_the_first_target_returning_with_it() {
    for revision in [8, RULES_REVISION] {
        let spell = index::THWART_THE_GRAVE;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[spell, index::GRIZZLY_BEARS, index::GLASSPOOL_MIMIC],
            &[],
        );
        let bear = hand_to_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        let mimic = hand_to_graveyard(&mut e, P0, index::GLASSPOOL_MIMIC);
        lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        cast_with_floating(&mut e, P0, spell);
        lk::aim(&mut e, &[bear], &[]);
        lk::aim(&mut e, &[mimic], &[]);
        lk::go_on(&mut e);
        if matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::EntryOrder,
                ..
            }
        ) {
            lk::choose(&mut e, &[bear]);
            lk::go_on(&mut e);
        }
        if revision < 9 {
            assert!(
                matches!(e.pending(),Pending::ChooseTargets{options,..} if options.contains(&bear)),
                "{:?}",
                e.pending()
            );
            lk::aim(&mut e, &[bear], &[]);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, mimic), Zone::Battlefield);
            continue;
        }
        assert!(
            !matches!(e.pending(),Pending::ChooseTargets{options,..} if options.contains(&bear))
        );
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
        assert_eq!(lk::zone_of(&e, mimic), Zone::Graveyard);
    }
}
