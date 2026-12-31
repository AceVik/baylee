#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_owner_can_split_the_attackers_and_order_the_cards_on_top() {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT],
            &[],
            &[],
            &[index::AETHERSPOUTS],
        );
        assert!(walk_to_own_main(&mut e, P1));
        assert!(walk_to_own_main(&mut e, P0));
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, P0, index::GRAY_OGRE);
        let giant = lk::obj(&e, P0, index::HILL_GIANT);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: [bear, ogre, giant]
                    .map(|id| (id, Defender::Player(P1)))
                    .to_vec(),
            },
        )
        .unwrap();
        pass_until(
            &mut e,
            |e| matches!(e.pending(),Pending::Priority{player,..} if *player==P1),
        );
        lk::float(&mut e, P1, &[(ManaColor::Blue, 5)]);
        cast_with_floating(&mut e, P1, index::AETHERSPOUTS);
        lk::go_on(&mut e);
        if revision < 9 {
            for id in [bear, ogre, giant] {
                assert!(
                    matches!(e.pending(),Pending::YesNo{player, prompt: baylee_engine::choice::YesNoPrompt::TopOfLibrary {card}, ..} if *player==P0 && *card==id),
                    "{:?}",
                    e.pending()
                );
                lk::yes_no(&mut e, id != ogre);
                assert_eq!(lk::zone_of(&e, id), Zone::Library);
            }
        } else {
            assert!(
                matches!(e.pending(),Pending::Arrange{player,cards,piles,..} if *player==P0 && cards.len()==3 && piles.len()==2),
                "{:?}",
                e.pending()
            );
            e.apply(
                P0,
                PlayerAction::Arrange {
                    piles: vec![vec![giant, bear], vec![ogre]],
                },
            )
            .unwrap();
        }
        lk::settle(&mut e);
        assert_eq!(lk::top_of(&e, P0, 2), [giant, bear]);
        assert_eq!(
            e.state().zones.list(ZoneLocation::Library(P0)).first(),
            Some(&ogre)
        );
    }
}
