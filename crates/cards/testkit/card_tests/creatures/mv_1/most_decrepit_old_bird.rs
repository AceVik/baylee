use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn speak_secrets_must_take_an_instant_or_sorcery_if_possible() {
    let card = card_index("34d34f2c-06ff-4acf-8f2f-ff867774b777");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[card, index::LIGHTNING_BOLT, index::PONDER],
            &[],
        );
        let bolt = lk::put_on_top(&mut e, P0, index::LIGHTNING_BOLT);
        let ponder = lk::put_on_top(&mut e, P0, index::PONDER);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        let id = in_hand(&e, P0, card).unwrap();
        e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
        let Pending::ChooseCastMode { options, .. } = e.pending() else {
            panic!("{:?}", e.pending())
        };
        let face = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Face(1)))
            .unwrap();
        e.apply(P0, PlayerAction::ChooseMode(face)).unwrap();
        let (who, options) = lk::card_choice(&mut e);
        assert_eq!(who, P0);
        assert!(options.contains(&bolt) && options.contains(&ponder));
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.pending()
                .answer_fault(&PlayerAction::ChooseObjects { objects: vec![] })
                .is_some(),
            revision >= 9
        );
        lk::choose(&mut e, &[bolt]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bolt), Zone::Hand);
        assert_eq!(lk::zone_of(&e, ponder), Zone::Graveyard);
    }
}
