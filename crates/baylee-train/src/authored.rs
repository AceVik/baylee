//! Read one hand-written Sol position. Every card outside the libraries is explicit.

use anyhow::{Context as _, Result, ensure};
use baylee_cards::decks::{DeckCard, LoadedDeck, by_name, preset_for};
use baylee_cards_dsl::CardDef;
use baylee_core::card_metadata::DeckChoices;
use baylee_core::preset::{
    AIProfile, BattlefieldSlot, GamePreset, HandSharingRule, HouseRules, LoopPolicy,
    MAX_CARDS_PER_SEAT, RULES_REVISION, ScenarioSetup, ScenarioStartStep, SeatController,
};
use serde::Deserialize;
use std::path::Path;

pub mod scenario;

const LIBRARY: usize = 20;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Position {
    name: String,
    life: [i32; 2],
    hand: Vec<String>,
    board: [Vec<String>; 2],
    library: [String; 2],
    max_turns: u32,
}

/// Read a first-main position for blind evaluation.
///
/// # Errors
/// Rejects unreadable files, invalid positions and scenario overrides.
pub fn read(path: &Path) -> Result<(String, GamePreset)> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let position: Position = serde_json::from_slice(&bytes).with_context(|| {
        format!(
            "parsing {} as a FirstMain position (board entries are names only, no scenario overrides)",
            path.display()
        )
    })?;
    let preset = position
        .preset()
        .with_context(|| format!("invalid position in {}", path.display()))?;
    Ok((position.name, preset))
}

fn card(name: &str) -> Result<&'static CardDef> {
    let def = by_name(name)
        .and_then(baylee_cards::by_index)
        .with_context(|| format!("unknown card {name:?}"))?;
    ensure!(def.is_fully_read(), "incomplete card {name:?}");
    baylee_cards::print_rules::validate_choices(def.index, DeckChoices::default())
        .map_err(anyhow::Error::msg)?;
    Ok(def)
}

impl Position {
    fn deck(&self, seat: usize, hand: &[String]) -> Result<LoadedDeck> {
        let board = &self.board[seat];
        ensure!(
            LIBRARY + board.len() + hand.len() <= MAX_CARDS_PER_SEAT,
            "too many cards for seat {seat}"
        );
        let basic = card(&self.library[seat])?;
        ensure!(
            baylee_cards::formats::is_basic_land(basic.index),
            "library {seat} needs a basic land"
        );
        // Let preset_for resolve printings for all zones together, then restore the zones.
        let mut main = vec![DeckCard::plain(basic.index); LIBRARY];
        for name in board {
            let def = card(name)?;
            ensure!(
                def.faces[0].types.is_permanent(),
                "{name:?} is not a permanent"
            );
            main.push(DeckCard::plain(def.index));
        }
        for name in hand {
            main.push(DeckCard::plain(card(name)?.index));
        }
        Ok(LoadedDeck {
            name: self.name.clone(),
            main,
            sideboard: Vec::new(),
            commanders: Vec::new(),
        })
    }

    fn preset(&self) -> Result<GamePreset> {
        self.preset_at(ScenarioStartStep::FirstMain)
    }

    fn preset_at(&self, start: ScenarioStartStep) -> Result<GamePreset> {
        self.preset_with_flags(start, Vec::new(), Vec::new())
    }

    fn preset_with_flags(
        &self,
        start: ScenarioStartStep,
        starting_tapped: Vec<BattlefieldSlot>,
        starting_summoning_sick: Vec<BattlefieldSlot>,
    ) -> Result<GamePreset> {
        ensure!(
            !self.name.trim().is_empty() && !self.name.contains(char::is_control),
            "expected a nonempty single-line name"
        );
        ensure!(self.life.iter().all(|&n| n > 0), "life must be positive");
        let mut preset = preset_for(1, &self.deck(0, &self.hand)?, &self.deck(1, &[])?);
        for (i, seat) in preset.seats.iter_mut().enumerate() {
            seat.starting_life = Some(self.life[i]);
            seat.starting_hand = Some(seat.deck.split_off(LIBRARY + self.board[i].len()));
            seat.starting_battlefield = seat.deck.split_off(LIBRARY);
        }
        preset.seats[0].controller = SeatController::Human { user_id: 1 };
        preset.seats[1].controller = SeatController::Ai(AIProfile {
            temperature_milli: 0,
            foresight: 0,
            ..AIProfile::EXPERT
        });
        preset.house_rules = HouseRules {
            rules_revision: RULES_REVISION,
            starting_player: Some(0),
            challenge_policy_seed: Some(2),
            decision_timeout_secs: 0,
            reconnect_window_secs: 0,
            time_extension_votes: false,
            timing_normalization: false,
            hand_sharing: HandSharingRule::Disabled,
            loop_policy: LoopPolicy::CompRulesDraw,
            scenario: Some(ScenarioSetup {
                ordered_libraries: true,
                skip_mulligans: true,
                start_step: Some(start),
                starting_tapped,
                starting_summoning_sick,
                max_turns: Some(self.max_turns),
                ..ScenarioSetup::default()
            }),
            ..HouseRules::default()
        };
        preset
            .validate()
            .with_context(|| format!("checking {start:?} setup (max_turns must be in 1..=100)"))?;
        Ok(preset)
    }
}

/// Read the original bytes of a phase-bound opening. The caller verifies admission.
///
/// # Errors
/// Rejects invalid positions, duplicate fields and a phase differing from the binding.
pub fn opening(bytes: &[u8], start: ScenarioStartStep) -> Result<(String, GamePreset)> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Opening {
        name: String,
        life: [i32; 2],
        hand: Vec<String>,
        board: [Vec<String>; 2],
        library: [String; 2],
        max_turns: u32,
        start_step: String,
    }
    let input: Opening = serde_json::from_slice(bytes)?;
    ensure!(
        serde_json::to_value(start)? == input.start_step,
        "opening phase differs from binding"
    );
    let position = Position {
        name: input.name,
        life: input.life,
        hand: input.hand,
        board: input.board,
        library: input.library,
        max_turns: input.max_turns,
    };
    let preset = position.preset_at(start)?;
    Ok((position.name, preset))
}

#[cfg(test)]
mod tests {
    use super::{LIBRARY, Position, by_name, read};
    use anyhow::{Context as _, Result};
    use baylee_engine::{choice::Pending, turn::Phase};
    use baylee_gamehost::Session;

    const INPUT: &str = r#"{"name":"zones","life":[14,17],"hand":["Forest"],
        "board":[["Plains","Plains"],["Island"]],"library":["Mountain","Swamp"],"max_turns":1}"#;

    #[test]
    fn starts_with_exact_zones_and_player_priority() -> Result<()> {
        let file = tempfile::NamedTempFile::new()?;
        std::fs::write(file.path(), INPUT)?;
        let (name, preset) = read(file.path())?;
        assert_eq!(name, "zones");
        for (seat, basic) in preset.seats.iter().zip(["Mountain", "Swamp"]) {
            assert_eq!(seat.deck.len(), LIBRARY);
            assert!(seat.deck.iter().all(|e| Some(e.card) == by_name(basic)));
        }
        assert_eq!(preset.seats[0].starting_battlefield.len(), 2);
        assert_eq!(preset.seats[0].starting_hand.as_ref().unwrap().len(), 1);
        assert_eq!(preset.seats[1].starting_hand, Some(Vec::new()));
        let game = Session::new(&preset).context("could not start position")?;
        assert!(game.is_challenge());
        assert_eq!(game.state().turn.phase, Phase::FirstMain);
        assert!(matches!(game.pending(), Pending::Priority { player, .. } if player.get() == 0));
        Ok(())
    }

    #[test]
    fn rejects_invalid_zones_and_turns() -> Result<()> {
        let mut position: Position = serde_json::from_str(INPUT)?;
        position.max_turns = 0;
        assert!(position.preset().is_err());
        position.max_turns = 1;
        position.library[1] = "Grizzly Bears".into();
        assert!(position.preset().is_err());
        position.library[1] = "Forest".into();
        position.board[0].push("Lightning Bolt".into());
        assert!(position.preset().is_err());
        Ok(())
    }
}
