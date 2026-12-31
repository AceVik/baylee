use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn destroying_the_artifact_does_not_depend_on_countering_its_ability() {
    let card = card_index("7bee3848-24e2-4e12-a341-a759214308c0");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::JAYEMDAE_TOME, index::SPIDER_PUNK],
            &[],
            &[],
            &[],
        );
        let tome = lk::obj(&e, P0, index::JAYEMDAE_TOME);
        let before = lk::cards_in_hand(&e, P0);
        lk::float(&mut e, P0, &[(ManaColor::Green, 5)]);
        activate(&mut e, P0, index::JAYEMDAE_TOME, 0);
        activate(&mut e, P0, card, 0);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("{:?}", e.pending());
        };
        assert_eq!(options.len(), 1);
        let ability = options[0];
        lk::aim(&mut e, &[ability], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), before + 1);
        assert_eq!(
            lk::zone_of(&e, tome),
            if revision >= 9 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}
