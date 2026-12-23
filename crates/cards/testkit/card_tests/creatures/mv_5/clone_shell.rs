//! Clone Shell: a card chosen among four hatches when it breaks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("94ab7d13-bcd7-419f-9e68-bd8e7ef66d42")
}

/// "Look at the top four cards of your library, exile one face down, then put
/// the rest on the bottom of your library in any order. When this creature
/// dies, turn the exiled card face up. If it's a creature card, put it onto
/// the battlefield under your control."
#[test]
fn a_creature_card_hatches_and_another_card_stays() {
    for (inside, hatches) in [(index::GRAY_OGRE, true), (index::LIGHTNING_BOLT, false)] {
        let mut e = kit::game_now(SEED, &[], &[], &[card(), inside], &[]);
        let imprinted = kit::put_on_top(&mut e, P0, inside);
        let four = kit::top_of(&e, P0, 4);
        kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        cast_with_floating(&mut e, P0, card());
        let (player, offered) = kit::card_choice(&mut e);
        assert_eq!((player, offered.len()), (P0, 4));
        kit::choose(&mut e, &[imprinted]);
        let order = [four[3], four[1], four[2]];
        assert_eq!(kit::arrange(&mut e, &order), P0);
        kit::settle(&mut e);
        let object = e.state().object(imprinted).unwrap();
        assert_eq!(object.zone, Zone::Exile);
        assert_eq!([P0, P1].map(|p| object.may_look_at_exile(p)), [true, false]);
        let library = e.state().zones.list(ZoneLocation::Library(P0));
        assert!(
            order.iter().all(|id| library[..3].contains(id)),
            "at the bottom"
        );
        let shell = kit::obj(&e, P0, card());
        kill(&mut e, shell);
        let object = e.state().object(imprinted).unwrap();
        assert_eq!(object.zone == Zone::Battlefield, hatches);
        assert!(
            !object
                .status
                .contains(baylee_engine::object::Status::FACE_DOWN)
        );
    }
}
