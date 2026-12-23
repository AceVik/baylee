//! The house drafts real boosters, builds from its picks and plays what it
//! built: a deck that never finishes a game, or asks for an answer the house
//! cannot give, is no deck to be paired with.

use baylee_ai::{AIProfile, HeuristicAgent};
use baylee_cards::draft::DraftSource;
use baylee_draft::{Draft, draft_sets};
use baylee_gamehost::{RegistryLookup, harness};

#[test]
fn the_house_plays_the_decks_it_drafts_from_real_boosters() {
    let sets = draft_sets(|_| true).sets;
    // Newest and oldest, so both a play booster and a print sheet are here.
    let complete: Vec<_> = sets.iter().filter(|set| set.complete()).collect();
    let mut chosen: Vec<_> = complete.iter().take(4).collect();
    chosen.extend(complete.iter().rev().take(3));
    for (seed, set) in (40..).zip(chosen) {
        let source = DraftSource::Booster {
            set: set.code.clone(),
        };
        let pod = Draft::new(&source, vec![true; 4], seed).expect("a complete set");
        let decks = pod.decks().expect("the house answers at once");
        for [first, second] in decks.as_chunks::<2>().0 {
            let preset = baylee_cards::decks::preset_for(seed, first, second);
            let agents = [
                HeuristicAgent::new(AIProfile::EXPERT),
                HeuristicAgent::new(AIProfile::EXPERT),
            ];
            let report = harness::play_report(RegistryLookup, &preset, &agents, 20_000);
            assert!(
                report.finished(),
                "{}, seed {seed}: {:?}; {:?}",
                set.name,
                report.halt,
                report.trail
            );
        }
    }
}
