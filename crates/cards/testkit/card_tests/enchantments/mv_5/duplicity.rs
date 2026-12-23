//! `cards/enchantments/mv_5/duplicity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

const P0: PlayerId = PlayerId::new(0);

fn duplicity() -> CardIndex {
    card_index("01072a45-ab1c-4d19-b493-76cf4aae351e")
}

/// Duplicity (`01072a45-ab1c-4d19-b493-76cf4aae351e`) — {3}{U}{U} Enchantment (Partial):
/// "When this enchantment enters, exile the top five cards of your library face down. ... At the beginning of your end step, discard a card."
#[test]
fn duplicity_exiles_five_face_down_on_etb_and_discards_at_end_step() {
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .hand(0, &[duplicity(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);

    let lib_before = engine.state().zones.list(ZoneLocation::Library(P0)).len();
    cast_from_hand(&mut engine, P0, duplicity());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(P0)).len(),
        lib_before - 5
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(P0)).len(), 5);
    for id in engine.state().zones.list(ZoneLocation::Exile(P0)) {
        assert!(
            engine
                .state()
                .object(*id)
                .unwrap()
                .status
                .contains(Status::FACE_DOWN)
        );
    }

    let hand_before_end = engine.state().zones.list(ZoneLocation::Hand(P0)).len();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected end-step discard prompt");
    };
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand_before_end - 1
    );
    reach_their_main_phase(&mut engine, PlayerId::new(1));
    let before = engine.state().zones.list(ZoneLocation::Hand(P0)).len();
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        before + 1
    );
}

/// The finished card, from rules revision 6 on; the tests above play it as every
/// older record does.
mod finished {
    //! Duplicity: two hands, one of them in exile.

    use super::*;
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    use kit::{P0, P1};

    fn card() -> CardIndex {
        card_index("01072a45-ab1c-4d19-b493-76cf4aae351e")
    }

    /// Duplicity cast with a Bolt and a Giant in hand, five cards of the library
    /// under it: the Bolt, the Giant and the five.
    fn two_hands() -> (Engine<RegistryLookup>, [ObjectId; 2], Vec<ObjectId>) {
        let kept = [index::LIGHTNING_BOLT, index::HILL_GIANT];
        let hand = [card(), kept[0], kept[1]];
        let mut e = kit::game_now(SEED, &[], &[], &hand, &[index::CONFISCATE]);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
        cast_with_floating(&mut e, P0, card());
        kit::settle(&mut e);
        let under = e.state().zones.list(ZoneLocation::Exile(P0)).clone();
        assert_eq!(under.len(), 5);
        let kept = kept.map(|c| in_hand(&e, P0, c).unwrap());
        (e, kept, under)
    }

    /// "At the beginning of your upkeep, you may exile all cards from your hand
    /// face down. If you do, put all other cards you own exiled with this
    /// enchantment into your hand." The cards just exiled are not among them.
    #[test]
    fn the_two_hands_change_places() {
        let (mut e, [bolt, giant], under) = two_hands();
        // "At the beginning of your end step, discard a card."
        let (player, offered) = kit::card_choice(&mut e);
        assert_eq!((player, offered.len()), (P0, 2));
        kit::choose(&mut e, &[bolt]);
        assert_eq!(kit::until_asked(&mut e), P0);
        assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
        kit::yes_no(&mut e, true);
        pass_until(&mut e, stack_is_empty);
        assert!(under.iter().all(|id| kit::zone_of(&e, *id) == Zone::Hand));
        assert_eq!(
            e.state().zones.list(ZoneLocation::Exile(P0)).as_slice(),
            [giant]
        );
    }

    /// "When you lose control of this enchantment, put all cards exiled with this
    /// enchantment into their owner's graveyard", when it is destroyed …
    #[test]
    fn destroyed_it_drops_what_it_held() {
        let (mut e, _, under) = two_hands();
        let duplicity = kit::obj(&e, P0, card());
        kill(&mut e, duplicity);
        assert!(
            under
                .iter()
                .all(|id| kit::zone_of(&e, *id) == Zone::Graveyard)
        );
    }

    /// … and when an opponent takes it.
    #[test]
    fn stolen_it_drops_what_it_held() {
        let (mut e, _, under) = two_hands();
        let duplicity = kit::obj(&e, P0, card());
        pass_until(&mut e, |e| {
            if matches!(e.pending(), Pending::ChooseCards { .. }) {
                return true;
            }
            kit::in_own_main(e, P1)
        });
        if let Pending::ChooseCards { options, .. } = e.pending().clone() {
            kit::choose(&mut e, &options[..1]);
        }
        pass_until(&mut e, |e| kit::in_own_main(e, P1));
        kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
        kit::cast_at(&mut e, P1, index::CONFISCATE, &[duplicity], &[]);
        assert_eq!(e.state().object(duplicity).unwrap().controller, P1);
        assert!(
            under
                .iter()
                .all(|id| kit::zone_of(&e, *id) == Zone::Graveyard)
        );
    }
}
