//! Toby, Beastie Befriender, played: a Beast that wants company, and wings for four tokens.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b4c27c89-fa50-4cf0-bf37-039732d16fef")
}

#[test]
fn the_beast_attacks_only_in_company_and_four_tokens_fly() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre()],
        &[],
        &[card(), index::DRAGON_FODDER, raise_the_alarm()],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::White, 5), (ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let beast = tokens_of(&e, P0)[0];
    assert_eq!(pt(&e, beast), (4, 4));
    let flying = baylee_cards_dsl::KeywordSet::FLYING;
    kit::cast_at(&mut e, P0, index::DRAGON_FODDER, &[], &[]);
    assert!(!keywords(&e, beast).contains(flying), "three tokens");
    kit::cast_at(&mut e, P0, raise_the_alarm(), &[], &[]);
    for token in tokens_of(&e, P0) {
        assert!(keywords(&e, token).contains(flying), "five tokens");
    }
    assert!(!keywords(&e, ogre).contains(flying));
    kit::next_main(&mut e, P0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert!(
        e.clone()
            .apply(
                P0,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(beast, Defender::Player(P1))]
                }
            )
            .is_err(),
        "not alone"
    );
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(beast, Defender::Player(P1)), (ogre, Defender::Player(P1))],
        },
    )
    .unwrap();
}
