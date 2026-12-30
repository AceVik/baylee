use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn declining_the_target_does_not_make_the_return_optional() {
    let card = card_index("af105cda-1f7c-4868-9407-a97c46bd762d");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::ORNITHOPTER],
            &[],
            &[card, index::MEMNITE, index::GRIZZLY_BEARS],
            &[],
        );
        let bear = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
        lk::into_graveyard(&mut e, P0, index::MEMNITE);
        lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        cast_with_floating(&mut e, P0, card);
        e.apply(P0, PlayerAction::ChooseNumber(5)).unwrap();
        lk::aim(&mut e, &[], &[]);
        let (who, options) = lk::card_choice(&mut e);
        assert_eq!(who, P0);
        assert!(options.contains(&bear));
        assert_eq!(
            e.pending()
                .answer_fault(&PlayerAction::ChooseObjects { objects: vec![] })
                .is_some(),
            revision >= 9
        );
        lk::choose(&mut e, &[bear]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
        assert!(is_tapped(&e, bear));
    }
}
