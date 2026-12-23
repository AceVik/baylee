//! Xira, the Golden Sting — {1}{B}{R}{G} — Legendary Creature — Insect Assassin (3/3)
//! An egg that hatches when its host dies.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("18d0e6e1-3824-465d-9245-21e0174f551f")
}

const EGG: CounterKind = baylee_cards_dsl::counters::EGG;

/// "Whenever Xira attacks, put an egg counter on another target creature
/// without an egg counter on it. When that creature dies, if it has an egg
/// counter on it, draw a card and create a 1/1 black Insect creature token with
/// flying." Without the egg its death brings nothing.
#[test]
fn a_host_that_dies_with_its_egg_hatches_an_insect() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for with_egg in [true, false] {
        let mut e = kit::game_now(SEED, &[card()], &[bears, giant], &[], &[]);
        let xira = kit::obj(&e, P0, card());
        let (host, other) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, giant));
        kit::set_counters(&mut e, other, EGG, 1);
        kit::attackers_offered(&mut e);
        let attackers = vec![(xira, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("a target was expected, got {:?}", e.pending())
        };
        assert_eq!(options.as_slice(), [host]);
        kit::aim(&mut e, &[host], &[]);
        kit::settle(&mut e);
        assert_eq!(counters_on(&e, host, EGG), 1);
        if !with_egg {
            kit::set_counters(&mut e, host, EGG, 0);
        }
        kit::to_step(&mut e, P0, Step::Main);
        let held = kit::cards_in_hand(&e, P0);
        kill(&mut e, host);
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), held + usize::from(with_egg));
        let insects = named(&e, "Insect");
        assert_eq!(insects.len(), usize::from(with_egg));
        for insect in insects {
            assert_eq!(e.state().object(insect).unwrap().controller, P0);
            assert!(keywords(&e, insect).contains(KeywordSet::FLYING));
        }
    }
}
