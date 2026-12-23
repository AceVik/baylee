//! Sivriss, Nightmare Speaker — {3}{B} — Legendary Creature — Snake Cleric Warlock (3/3)
//! Three life from each opponent, or a card for you.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed15a3c4-110e-4f08-bf09-fabbf5b4eeb9")
}

const P2: PlayerId = PlayerId::new(2);

/// A table of three under the rules of today.
fn three(mine: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let rules = baylee_core::preset::HouseRules {
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..baylee_core::preset::HouseRules::default()
    };
    let mut e = Duel::table(SEED, forest(), 3)
        .house_rules(rules)
        .battlefield(0, mine)
        .hand(0, hand)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// "{T}, Sacrifice another creature or an artifact: For each opponent, you mill
/// a card, then return that card from your graveyard to your hand unless that
/// player pays 3 life." One pays for the first card, the other keeps their life
/// and gives the second one back.
#[test]
fn every_opponent_pays_for_a_card_of_their_own() {
    let (ring, bears, bolt) = (index::SOL_RING, index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = three(&[card(), ring], &[bears, bolt]);
    let second = kit::put_on_top(&mut e, P0, bolt);
    let first = kit::put_on_top(&mut e, P0, bears);
    let (sivriss, fodder) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, ring));
    let before = [P0, P1, P2].map(|seat| kit::life(&e, seat));
    activate(&mut e, P0, card(), 0);
    if let Pending::ChooseCards { options, .. } = e.pending() {
        assert!(!options.contains(&sivriss), "another creature");
        kit::choose(&mut e, &[fodder]);
    }
    assert_eq!(kit::zone_of(&e, fodder), Zone::Graveyard);
    let mut asked = Vec::new();
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            asked.push(*player);
            Some(PlayerAction::YesNo(*player == P1))
        }
        _ => None,
    });
    assert_eq!(asked, [P1, P2]);
    assert_eq!(kit::zone_of(&e, first), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, second), Zone::Hand);
    let now = [P0, P1, P2].map(|seat| kit::life(&e, seat));
    assert_eq!(now, [before[0], before[1] - 3, before[2]]);
}
