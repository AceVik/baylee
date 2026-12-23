//! Writ of Passage: a small creature goes past every blocker, with the Aura
//! or by forecast.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1ea7f839-e3b8-4aff-b850-c0a98b06ae14")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// "Whenever enchanted creature attacks, if its power is 2 or less, it can't
/// be blocked this turn."
#[test]
fn an_enchanted_small_attacker_is_unblockable_and_a_giant_is_not() {
    for (name, small) in [(index::GRIZZLY_BEARS, true), (index::HILL_GIANT, false)] {
        let mut e = kit::game_now(SEED, &[name], &[index::GRAY_OGRE], &[card()], &[]);
        let host = kit::obj(&e, P0, name);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        kit::cast_at(&mut e, P0, card(), &[host], &[]);
        assert!(
            !keywords(&e, host).contains(KeywordSet::UNBLOCKABLE),
            "only by attacking"
        );
        swing(&mut e, &[host]);
        kit::settle(&mut e);
        assert_eq!(
            keywords(&e, host).contains(KeywordSet::UNBLOCKABLE),
            small,
            "{name:?}"
        );
    }
}

/// "Forecast — {1}{U}, Reveal this card from your hand: Target creature with
/// power 2 or less can't be blocked this turn."
#[test]
fn forecast_works_in_your_upkeep_and_once() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears, giant], &[], &[card()], &[]);
    let small = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!kit::offered(&e, card(), P0, 2), "not in the main phase");
    kit::to_step(&mut e, P0, baylee_engine::turn::Step::Upkeep);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    activate(&mut e, P0, card(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a creature with power 2 or less: {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &[small]);
    kit::aim(&mut e, &[small], &[]);
    kit::settle(&mut e);
    assert!(keywords(&e, small).contains(KeywordSet::UNBLOCKABLE));
    assert!(in_hand(&e, P0, card()).is_some(), "only revealed");
    assert!(!kit::offered(&e, card(), P0, 2), "once each turn");
}
