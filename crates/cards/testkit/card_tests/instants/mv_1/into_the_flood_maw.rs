use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn gift_changes_the_legal_target_and_delivers_one_tapped_fish() {
    let card = card_index("8cb36a67-9206-4665-a03f-64f52ba559c4");
    for gift in [false, true] {
        let mut e = kit::game_now(
            SEED,
            &[llanowar_elves()],
            &[llanowar_elves(), sol_ring(), forest()],
            &[card],
            &[],
        );
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, card);
        kit::yes_no(&mut e, gift);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("{:?}", e.pending())
        };
        let elf = kit::obj(&e, P1, llanowar_elves());
        let ring = kit::obj(&e, P1, sol_ring());
        assert_eq!(options.len(), 1 + usize::from(gift));
        assert!(options.contains(&elf));
        assert_eq!(options.contains(&ring), gift);
        let target = if gift { ring } else { elf };
        kit::aim(&mut e, &[target], &[]);
        kit::settle(&mut e);
        assert_eq!(e.state().object(target).unwrap().zone, Zone::Hand);
        let tokens: Vec<_> = e
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&id| e.state().object(id).unwrap().card.is_none())
            .collect();
        assert_eq!(tokens.len(), usize::from(gift));
        if let Some(&fish) = tokens.first() {
            assert_eq!(e.state().object(fish).unwrap().controller, P1);
            assert!(is_tapped(&e, fish));
            assert_eq!(pt(&e, fish), (1, 1));
            assert!(
                e.state()
                    .object(fish)
                    .unwrap()
                    .characteristics()
                    .subtypes
                    .contains(baylee_core::generated::subtypes::creature::FISH)
            );
        }
    }
}

#[test]
fn only_offer_gift_choices_with_a_legal_target() {
    let card = card_index("8cb36a67-9206-4665-a03f-64f52ba559c4");
    let arbor = card_index("e996cd67-739c-40f4-b276-0042acf26c71");
    for permanent in [arbor, sol_ring()] {
        let mut e = kit::game_now(SEED, &[], &[permanent], &[card], &[]);
        let target = kit::obj(&e, P1, permanent);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        assert!(kit::castable(&e, P0, card));
        cast_with_floating(&mut e, P0, card);
        if permanent == sol_ring() {
            assert!(matches!(e.pending(),Pending::ChoosePlayer {options,..} if options == &[P1]));
            e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        kit::aim(&mut e, &[target], &[]);
        kit::settle(&mut e);
        assert_eq!(e.state().object(target).unwrap().zone, Zone::Hand);
        assert_eq!(
            e.state().zones.list(ZoneLocation::Battlefield).len(),
            usize::from(permanent == sol_ring())
        );
    }
}
