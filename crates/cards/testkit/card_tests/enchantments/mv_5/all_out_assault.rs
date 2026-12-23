//! All-Out Assault: a second combat phase, and creatures that untap for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("de8c0e2d-3207-4bc6-83ef-91e33b26a981")
}

/// "When this enchantment enters, if it's your main phase, there is an
/// additional combat phase after this phase followed by an additional main
/// phase. When you next attack this turn, untap each creature you control."
#[test]
fn it_attacks_twice_and_untaps_once() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(pt(&e, mine), (3, 3));
    let chars = e.state().object(mine).unwrap().characteristics();
    assert!(chars.keywords.contains(KeywordSet::DEATHTOUCH));

    strike(&mut e, &[mine]);
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, mine), "the first attack untaps it");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert_eq!(e.state().turn.active, P0, "still the same turn");
    assert_eq!(kit::life(&e, P1), 17);
    strike(&mut e, &[mine]);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, mine), "only the next attack untapped it");
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::life(&e, P1), 14);
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
