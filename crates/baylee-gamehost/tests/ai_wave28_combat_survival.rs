//! House AI (`HeuristicAgent::EXPERT`) survival over the Wave 28 co-attacker,
//! co-blocker, and strictly-greater-power combat creatures (`Ember Beast`,
//! `Mogg Flunkies`, `Okk`, `Orcish Conscripts`, `Scarred Puma`).

use baylee_ai::{AIProfile, HeuristicAgent};
use baylee_cards_pool as _;
use baylee_core::ids::PlayerId;
use baylee_core::preset::{DeckEntry, GamePreset};
use baylee_engine::choice::Pending;
use baylee_engine::engine::Engine;
use baylee_gamehost::{PlayerView, RegistryLookup, SeatContext, owed_payment, player_view, view};

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect("registered card"),
        print: baylee_core::ids::PrintRef::new(0),
    }
}

fn agent_view(engine: &Engine<RegistryLookup>, seat: PlayerId, seq: u64) -> PlayerView {
    let pending = engine.pending();
    player_view(
        engine.state(),
        seat,
        seq,
        Some(pending),
        &SeatContext {
            awaiting: view::awaiting_for(engine, seat),
            decision_player: pending.asked(),
            controlled_players: engine.controlled_players(seat),
            deciding: view::deciding(engine),
            owed: owed_payment(engine),
            inspected_cards: engine.inspected_cards(),
            ..Default::default()
        },
        &[],
    )
}

fn build_table(seed: u64) -> GamePreset {
    let mut preset = baylee_cards::decks::probe_preset(seed, entry("Mountain").card).unwrap();
    let cards = |names: &[&str]| names.iter().map(|name| entry(name)).collect::<Vec<_>>();
    preset.seats[0].starting_battlefield = cards(&[
        "Mountain",
        "Mountain",
        "Forest",
        "Mogg Flunkies",
        "Okk",
        "Scarred Puma",
        "Llanowar Elves",
    ]);
    preset.seats[0].starting_hand = Some(cards(&[
        "Ember Beast",
        "Orcish Conscripts",
        "Shivan Dragon",
    ]));
    preset.seats[1].starting_battlefield = cards(&[
        "Mountain",
        "Mountain",
        "Forest",
        "Ember Beast",
        "Orcish Conscripts",
        "Okk",
        "Grizzly Bears",
    ]);
    preset.seats[1].starting_hand =
        Some(cards(&["Mogg Flunkies", "Scarred Puma", "Shivan Dragon"]));
    preset
}

#[test]
fn house_ai_plays_wave28_group_combat_creatures_with_zero_fallbacks() {
    for seed in [281, 282] {
        let mut engine = Engine::new(&build_table(seed), RegistryLookup).unwrap();
        let agents = [
            HeuristicAgent::new(AIProfile::EXPERT),
            HeuristicAgent::new(AIProfile::EXPERT),
        ];
        for seq in 0_u64..600 {
            let pending = engine.pending().clone();
            if matches!(pending, Pending::GameOver { .. }) || engine.state().turn.number > 6 {
                break;
            }
            let actor = engine.decision_actor().expect("an active decision actor");
            let view = agent_view(&engine, actor, seq);
            let action = agents[usize::from(actor.get())].act_with_context(
                &view,
                &pending,
                &engine.decision_context(),
            );
            engine
                .apply(actor, action.clone())
                .unwrap_or_else(|err| panic!("seed {seed} seq {seq}: {action:?} refused: {err}"));
        }
        for (seat, agent) in agents.iter().enumerate() {
            assert_eq!(
                agent.fallbacks(),
                0,
                "seed {seed}: seat {seat} triggered an illegal-action fallback"
            );
        }
    }
}
