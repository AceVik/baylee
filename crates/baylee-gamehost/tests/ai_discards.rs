//! The house discarding as many cards as it is told to, and the ones it
//! misses least (`AIProfile::FULL_DISCARDS`, generation 41).

use baylee_ai::{AIProfile, HeuristicAgent};
use baylee_engine::choice::{ChoicePrompt, Pending, PlayerAction};
use baylee_engine::zone::ZoneLocation;

use crate::house_table::{ME, Table, resolve};

/// Resolves Careful Study ("Draw two cards, then discard two cards") with
/// `profile` choosing, the Angel first in its hand: whether the Angel was
/// discarded, how many cards were, and how many answers had to be mended.
fn studies(profile: AIProfile) -> (bool, usize, usize) {
    let hand = ["Serra Angel", "Careful Study", "Hill Giant"];
    let mine = ["Island", "Plains", "Plains", "Plains", "Plains", "Plains"];
    let mut table = Table::open_now("Plains", &hand, &mine, &[]);
    let (angel, study) = (table.card("Serra Angel"), table.card("Careful Study"));
    let source = table.mine("Island")[0];
    table.apply(PlayerAction::ActivateManaAbility { source });
    table.apply(PlayerAction::CastSpell { card: study });
    let agent = HeuristicAgent::new(profile);
    resolve(&mut table, &|table, pending| {
        let discard = matches!(
            pending,
            Pending::ChooseCards {
                player: ME,
                min: 2,
                max: 2,
                prompt: ChoicePrompt::Discard,
                ..
            }
        );
        let context = table.engine.decision_context();
        discard.then(|| agent.act_with_context(&table.view(), pending, &context))
    });
    let state = table.engine.state();
    let graveyard = state.zones.list(ZoneLocation::Graveyard(ME));
    let gone = graveyard.iter().filter(|id| **id != study).count();
    (graveyard.contains(&angel), gone, agent.fallbacks())
}

#[test]
fn the_house_discards_the_two_it_misses_least() {
    for (name, now) in AIProfile::NAMED {
        // It named one, and the first card of its hand was put to it. A novice
        // reads no cards and gives the first two, then as now.
        let before = now.at_generation(AIProfile::FULL_DISCARDS - 1);
        let mended = usize::from(now.card_skill() >= 2);
        assert_eq!(studies(before), (true, 2, mended), "{name} before");
        let gives_the_angel = now.card_skill() == 0;
        assert_eq!(studies(now), (gives_the_angel, 2, 0), "{name}");
    }
}
