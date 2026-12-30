#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_creatures_controller_orders_the_revealed_remainder() {
    use baylee_engine::zone::ZoneLocation;
    let card = index::PROTEUS_STAFF;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[index::HILL_GIANT],
            &[],
            &[index::GRIZZLY_BEARS, index::ISLAND, index::MOUNTAIN],
        );
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bear = lk::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
        let island = lk::put_on_top(&mut e, P1, index::ISLAND);
        let mountain = lk::put_on_top(&mut e, P1, index::MOUNTAIN);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        activate(&mut e, P0, card, 0);
        lk::aim(&mut e, &[giant], &[]);
        lk::go_on(&mut e);
        let Pending::Arrange { player, cards, .. } = e.pending() else {
            panic!("expected a bottom order, got {:?}", e.pending())
        };
        assert_eq!(*player, P1);
        assert_eq!(cards, &[mountain, island]);
        e.apply(
            P1,
            PlayerAction::Arrange {
                piles: vec![vec![island, mountain]],
            },
        )
        .unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
        let library = e.state().zones.list(ZoneLocation::Library(P1));
        assert_eq!(library[2], giant);
        assert!(library[..2].contains(&island) && library[..2].contains(&mountain));
    }
}
