//! 24 handcrafted tactical MTG Advent Calendar puzzles (Doors `1..=24`),
//! deterministic [`GamePreset`] / [`Session`] launcher, and fast replay verifier.
//!
//! Every puzzle runs on real `baylee-engine` rules with real cards from the
//! compiled `baylee-cards` registry and a frozen, zero-noise House-AI opponent
//! (`temperature_milli = 0`, `foresight = 0`, fixed `challenge_policy_seed`) so
//! local play (`LocalHost` / `ProcessHost`) and gateway verification produce
//! bit-identical results.

use std::fmt;

use baylee_core::ids::{CardIndex, PlayerId, PrintRef};
use baylee_core::preset::{
    AIProfile, BattlefieldSlot, DeckEntry, FormatId, GamePreset, HouseRules, LoopPolicy, PrintInfo,
    ScenarioSetup, ScenarioStartStep, SeatCapabilities, SeatController, SeatGraveyard, SeatSpec,
    StartingCounter, StartingCounters,
};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::Victor;
use serde::{Deserialize, Serialize};

use crate::Session;

mod doors;
#[cfg(test)]
mod tests;

/// Total number of Advent Calendar doors (`1..=24`).
pub const DOORS: u8 = 24;

/// Maximum number of actions accepted by [`verify_solution`].
pub const MAX_SOLUTION_ACTIONS: usize = 256;

/// Base RNG seed for Advent puzzle presets (combined with the door number).
const ADVENT_PRESET_SEED_BASE: u64 = 0xAD7E_4700_0000_0000;

/// Base frozen opponent policy seed for Advent puzzles (combined with door).
const ADVENT_POLICY_SEED_BASE: u64 = 0xAD7E_47A1_0000_0000;

/// Progressive tactical difficulty tier of an Advent door.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PuzzleDifficulty {
    /// Doors 1–4: crisp beginner 1-turn lethal & combat tricks.
    Beginner,
    /// Doors 5–10: combat keywords & instant removal before blockers.
    Keywords,
    /// Doors 11–17: stack timing, sacrifice/blink/bounce, mana & graveyard.
    Synergy,
    /// Doors 18–24: master multi-step lethal lines & Door 24 finale.
    Master,
}

/// Bilingual German and English puzzle text.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize)]
pub struct LocalizedText {
    /// German copy.
    pub de: &'static str,
    /// English copy.
    pub en: &'static str,
}

impl LocalizedText {
    /// Selects German when `german` is true, otherwise English.
    #[must_use]
    pub const fn pick(self, german: bool) -> &'static str {
        if german { self.de } else { self.en }
    }
}

/// Public catalog metadata for one Advent Calendar puzzle door.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize)]
pub struct AdventPuzzleMeta {
    /// Door number (`1..=24`).
    pub door: u8,
    /// Difficulty tier.
    pub difficulty: PuzzleDifficulty,
    /// Localized door title.
    pub title: LocalizedText,
    /// Localized tactical objective shown in the table HUD.
    pub goal: LocalizedText,
    /// Two progressive localized hints.
    pub hints: [LocalizedText; 2],
    /// Localized opponent display name.
    pub opponent: LocalizedText,
    /// Maximum turns allowed (`state.turn.number`, 1–3).
    pub max_turns: u8,
}

/// Errors produced when building, launching, or verifying an Advent puzzle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PuzzleError {
    /// Door number is outside `1..=24`.
    InvalidDoor(u8),
    /// A card referenced by the puzzle is missing from the compiled card pool.
    MissingCard(&'static str),
    /// The generated preset failed structural validation or session start.
    SessionInit(u8),
    /// Submitted action list exceeded [`MAX_SOLUTION_ACTIONS`].
    TooManyActions,
}

impl fmt::Display for PuzzleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDoor(door) => {
                write!(f, "invalid advent door {door}: expected 1..={DOORS}")
            }
            Self::MissingCard(name) => write!(f, "card missing from compiled pool: {name}"),
            Self::SessionInit(door) => {
                write!(f, "failed to initialize puzzle session for door {door}")
            }
            Self::TooManyActions => {
                write!(
                    f,
                    "solution action list exceeds maximum length ({MAX_SOLUTION_ACTIONS})"
                )
            }
        }
    }
}

impl std::error::Error for PuzzleError {}

/// Declarative permanent on a starting battlefield.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PermanentSpec {
    pub(crate) name: &'static str,
    pub(crate) tapped: bool,
    pub(crate) summoning_sick: bool,
    pub(crate) counters: &'static [(&'static str, u16)],
}

impl PermanentSpec {
    pub(crate) const fn untapped(name: &'static str) -> Self {
        Self {
            name,
            tapped: false,
            summoning_sick: false,
            counters: &[],
        }
    }

    pub(crate) const fn tapped(name: &'static str) -> Self {
        Self {
            name,
            tapped: true,
            summoning_sick: false,
            counters: &[],
        }
    }
}

/// Declarative per-seat starting state for one puzzle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SeatBoardSpec {
    pub(crate) life: i32,
    pub(crate) battlefield: &'static [PermanentSpec],
    pub(crate) hand: &'static [&'static str],
    pub(crate) graveyard: &'static [&'static str],
    pub(crate) library_top: &'static [&'static str],
}

/// Full declarative blueprint for one Advent door puzzle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DoorBlueprint {
    pub(crate) meta: AdventPuzzleMeta,
    pub(crate) player: SeatBoardSpec,
    pub(crate) opponent: SeatBoardSpec,
    pub(crate) start_step: ScenarioStartStep,
}

/// Returns the ordered 24-door Advent puzzle catalog (`door` 1 through 24).
#[must_use]
pub fn catalog() -> &'static [AdventPuzzleMeta] {
    &doors::CATALOG
}

/// Looks up catalog metadata for a single door (`1..=24`).
#[must_use]
pub fn meta(door: u8) -> Option<&'static AdventPuzzleMeta> {
    if !(1..=DOORS).contains(&door) {
        return None;
    }
    doors::CATALOG.get(usize::from(door - 1))
}

/// Builds the deterministic [`GamePreset`] for `door` (`1..=24`).
///
/// The returned preset encodes the entire board, hand, graveyard, ordered
/// library, tapped/sickness flags, starting step, turn limit, and frozen
/// zero-noise House-AI opponent so desktop `ProcessHost`, embedded `LocalHost`,
/// [`launch_local`], and [`verify_solution`] execute bit-identically.
///
/// # Errors
/// Returns [`PuzzleError::InvalidDoor`] if `door` is outside `1..=24` or
/// [`PuzzleError::MissingCard`] if any card cannot be resolved in the pool.
pub fn preset(door: u8) -> Result<GamePreset, PuzzleError> {
    let blueprint = doors::blueprint(door).ok_or(PuzzleError::InvalidDoor(door))?;
    build_preset(blueprint)
}

/// Launches a deterministic local [`Session`] for `door` (`1..=24`).
///
/// # Errors
/// Returns [`PuzzleError`] if the door is invalid, a card is missing, or the
/// engine refuses the preset.
pub fn launch_local(door: u8) -> Result<Session, PuzzleError> {
    let preset = preset(door)?;
    let mut session = Session::new(&preset).ok_or(PuzzleError::SessionInit(door))?;
    let meta = meta(door).ok_or(PuzzleError::InvalidDoor(door))?;
    session.describe(
        format!("advent-door-{door:02}"),
        vec!["You".to_string(), meta.opponent.en.to_string()],
    );
    Ok(session)
}

/// Replays `actions` against the real `baylee-engine` and deterministic House-AI
/// for `door` (`1..=24`), returning `Ok(true)` iff Seat 0 wins cleanly.
///
/// Seat automation (`action.is_automation_setting()`: a priority hold, an
/// ability yield or standing answer) is replayed where the trace has it, as a
/// live table applies it. A hold makes the engine pass for the seat, and those
/// passes are not in the trace: skipping the hold left the replay waiting at
/// a priority the player's own table had passed, so a real win played with
/// "let the stack resolve" failed verification.
///
/// # Errors
/// Returns [`PuzzleError::InvalidDoor`] for out-of-range doors,
/// [`PuzzleError::TooManyActions`] when `actions.len() > MAX_SOLUTION_ACTIONS`,
/// or [`PuzzleError::MissingCard`] / [`PuzzleError::SessionInit`] on setup failure.
pub fn verify_solution(door: u8, actions: &[PlayerAction]) -> Result<bool, PuzzleError> {
    if !(1..=DOORS).contains(&door) {
        return Err(PuzzleError::InvalidDoor(door));
    }
    if actions.len() > MAX_SOLUTION_ACTIONS {
        return Err(PuzzleError::TooManyActions);
    }
    let mut session = launch_local(door)?;
    session.discard_frames();
    let seat = PlayerId::new(0);
    let _ = session.pump();
    for action in actions {
        if matches!(session.pending(), Pending::GameOver(_)) {
            break;
        }
        if session.act(seat, action.clone()).is_err() {
            return Ok(false);
        }
        if session.needs_pump() {
            let _ = session.pump();
        }
    }
    if session.needs_pump() {
        let _ = session.pump();
    }
    Ok(matches!(
        session.pending(),
        Pending::GameOver(result) if result.winner == Some(Victor::Player(seat))
    ))
}

/// Frozen, zero-noise House-AI profile used for all Advent puzzle opponents.
const fn puzzle_opponent_profile() -> AIProfile {
    AIProfile {
        lookahead: 2,
        temperature_milli: 0,
        mulligan_skill: 2,
        politics: baylee_core::preset::Politics::AttackLeader,
        hold_up: baylee_core::preset::HoldUp::ThreatAware,
        sight: baylee_core::preset::Sight::Fair,
        generation: AIProfile::GENERATION,
        foresight: 0,
    }
}

fn resolve_entry(
    name: &'static str,
    prints: &mut Vec<PrintInfo>,
    print_map: &mut std::collections::BTreeMap<CardIndex, PrintRef>,
) -> Result<DeckEntry, PuzzleError> {
    let card = baylee_cards::decks::by_name(name).ok_or(PuzzleError::MissingCard(name))?;
    let print = if let Some(&existing) = print_map.get(&card) {
        existing
    } else {
        let idx = u16::try_from(prints.len()).expect("puzzle print table fits u16");
        prints.push(baylee_cards::decks::reference_print(card));
        let pref = PrintRef::new(idx);
        print_map.insert(card, pref);
        pref
    };
    Ok(DeckEntry {
        card,
        print,
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    })
}

#[allow(clippy::too_many_lines)] // linear preset assembly mirrors GameState::from_preset
fn build_preset(bp: &DoorBlueprint) -> Result<GamePreset, PuzzleError> {
    let mut prints = Vec::new();
    let mut print_map = std::collections::BTreeMap::new();
    let mut starting_counters = Vec::new();
    let mut starting_tapped = Vec::new();
    let mut starting_summoning_sick = Vec::new();
    let mut starting_graveyards = Vec::new();

    let mut seats = Vec::with_capacity(2);
    for (seat_idx, (spec, controller)) in [
        (bp.player, SeatController::Human { user_id: 1 }),
        (bp.opponent, SeatController::Ai(puzzle_opponent_profile())),
    ]
    .into_iter()
    .enumerate()
    {
        let mut starting_battlefield = Vec::with_capacity(spec.battlefield.len());
        for (perm_idx, perm) in spec.battlefield.iter().enumerate() {
            starting_battlefield.push(resolve_entry(perm.name, &mut prints, &mut print_map)?);
            if perm.tapped {
                starting_tapped.push(BattlefieldSlot {
                    seat: seat_idx,
                    permanent: perm_idx,
                });
            }
            if perm.summoning_sick {
                starting_summoning_sick.push(BattlefieldSlot {
                    seat: seat_idx,
                    permanent: perm_idx,
                });
            }
            if !perm.counters.is_empty() {
                starting_counters.push(StartingCounters {
                    seat: seat_idx,
                    permanent: perm_idx,
                    counters: perm
                        .counters
                        .iter()
                        .map(|&(kind, amount)| StartingCounter {
                            kind: kind.to_string(),
                            amount,
                        })
                        .collect(),
                });
            }
        }

        let mut starting_hand = Vec::with_capacity(spec.hand.len());
        for &name in spec.hand {
            starting_hand.push(resolve_entry(name, &mut prints, &mut print_map)?);
        }

        if !spec.graveyard.is_empty() {
            let mut cards = Vec::with_capacity(spec.graveyard.len());
            for &name in spec.graveyard {
                cards.push(resolve_entry(name, &mut prints, &mut print_map)?);
            }
            starting_graveyards.push(SeatGraveyard {
                seat: seat_idx,
                cards,
            });
        }

        let library_cards = if spec.library_top.is_empty() {
            &["Plains", "Plains", "Plains", "Plains", "Plains", "Plains"][..]
        } else {
            spec.library_top
        };
        let mut deck = Vec::with_capacity(library_cards.len());
        for &name in library_cards {
            deck.push(resolve_entry(name, &mut prints, &mut print_map)?);
        }

        seats.push(SeatSpec {
            controller,
            capabilities: SeatCapabilities::default(),
            deck,
            sideboard: Vec::new(),
            commanders: Vec::new(),
            starting_life: Some(spec.life),
            starting_hand: Some(starting_hand),
            starting_battlefield,
            emblems: Vec::new(),
            team: None,
        });
    }

    let door = u64::from(bp.meta.door);
    let house_rules = HouseRules {
        mulligan_free_first: false,
        free_mulligans: Some(0),
        starting_counters,
        loop_policy: LoopPolicy::CompRulesDraw,
        decision_timeout_secs: 0,
        reconnect_window_secs: 0,
        starting_player: Some(0),
        auto_discard_empty_optional_triggers: true,
        timing_normalization: false,
        takebacks: false,
        time_extension_votes: false,
        order_triggers: false,
        divide_trample: false,
        hand_sharing: baylee_core::preset::HandSharingRule::Disabled,
        challenge_policy_seed: Some(ADVENT_POLICY_SEED_BASE + door),
        ranked_duel: false,
        opening: Vec::new(),
        supplies: Vec::new(),
        idle_guard_seats: Vec::new(),
        rule_pack: None,
        scenario: Some(ScenarioSetup {
            ordered_libraries: true,
            skip_mulligans: true,
            start_step: Some(bp.start_step),
            starting_graveyards,
            starting_tapped,
            starting_summoning_sick,
            max_turns: Some(u32::from(bp.meta.max_turns)),
        }),
    };

    let preset = GamePreset {
        format: FormatId::Freeform,
        seed: ADVENT_PRESET_SEED_BASE + door,
        house_rules,
        modifiers: Vec::new(),
        prints,
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        seats,
    };
    preset
        .validate()
        .map_err(|_| PuzzleError::SessionInit(bp.meta.door))?;
    Ok(preset)
}
