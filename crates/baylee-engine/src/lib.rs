//! baylee-engine — the deterministic MTG rules kernel (no I/O, no async).
//!
//! Module layout is normative (see `docs/engine-internals.md`); modules are
//! implemented across M1 (state kernel, turn engine, ability runtime) and
//! M2 (layers, replacement chains, unusual casting, copy machinery).

#![warn(missing_docs)]
// The card test crates' build opens internals to them (`test-support`); the
// shipped build is the one these lints hold.
#![cfg_attr(
    feature = "test-support",
    allow(
        dead_code,
        missing_docs,
        private_interfaces,
        private_bounds,
        unused_imports
    )
)]

// The test kit names the engine `baylee_engine`, in the card test crates and here.

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;
#[cfg(test)]
extern crate self as baylee_engine;

/// Dense, generational, O(1)-clone object storage.
pub mod arena;

/// Composable copiable ability definitions and their printed provenance.
pub mod copiable_abilities;
/// `GameObject`, `ObjectKind`, `Characteristics`, counters, status.
pub mod object;
/// Semantic text changes on exact rules incarnations.
pub mod text_changes;

/// Zones and their ordered storage; library order IS the data.
pub mod zone;

/// `GameEvent`, event batches, and the journal.
pub mod event;

pub mod emperor;
/// Compiled, setup-only native rule packs using ordinary engine objects.
pub mod extensions;
/// `GameState`: the complete, cloneable, hashable world.
pub mod state;
mod static_rules;
pub mod target_side;

/// Phases, steps, and turn bookkeeping.
pub mod turn;

/// Seeded RNG (`ChaCha8`); every roll journaled.
pub mod rng;

/// The engine driver: turn/priority state machine (M1.S2).
pub mod engine;

/// The choice contract: `Pending` requests and `PlayerAction` answers.
pub mod choice;

/// Casting, land plays, intrinsic mana abilities, stack resolution.
pub mod casting;

/// Mana payment legality and auto-payment.
pub mod mana_pay;
pub mod mana_provenance;

pub mod battle;
/// Structured combat state machine.
pub mod combat;

/// State-based actions, CR 704 fixpoint.
pub mod sba;

/// Game results and win/lose evaluation.
pub mod win;

/// Triggered abilities: collection and APNAP ordering.
pub mod trigger;

/// Evaluation of DSL data: filters, amounts, target options.
pub mod eval;
/// Every creature type and every land type, by rules revision.
pub mod every_type;

/// Effect resolution: the op interpreter with choice continuations.
pub mod resolve;

/// Characteristic projection: layers 1–7, dependency, cached recompute.
pub mod layers;

/// `ContinuousEffect`, `EffectTable`, modifiers, durations.
pub mod effects;

/// Replacement rules that multiply, CR 614: Doubling Season and its kin.
pub mod replacement;

pub mod granted;
/// The planar deck and die of a Planechase game (CR 901).
pub mod planar;
/// Prevention shields, CR 615: "prevent the next N damage", Fog.
pub mod prevention;

/// Endless-loop detection for decision-free segments (house rule).
pub mod loops;

// Phasing out and in, with what is attached (CR 702.26): `GameState`
// methods the resolver and the untap step share.
#[cfg(feature = "test-support")]
pub mod damage;
#[cfg(not(feature = "test-support"))]
mod damage;
mod damage_history;
#[cfg(feature = "test-support")]
pub mod entry;
#[cfg(not(feature = "test-support"))]
mod entry;
mod graveyard_order;
mod hasher;
pub mod mana_rules;
#[cfg(feature = "test-support")]
pub mod permanent_guards;
#[cfg(not(feature = "test-support"))]
mod permanent_guards;
mod phasing;
mod preparation;
mod sources;
mod trigger_modes;

// The L4 firing recorder, `BAYLEE_ABILITY_LOG` (test binaries only: this
// crate's and the card test crates';
// `docs/cards/verification-hooks.md`).
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod ability_log;

// NOTE: the roadmap items (pipeline formalization, replacement registry,
// legality precompute, cost model, unusual casting, copy machinery, format
// modifiers, automation, dev mode, loop detection, scripted modifiers)
// live in docs/engine/mechanics-roadmap.md. They deliberately have no
// empty module stubs here — a stub with a doc comment reads as shipped
// code.

mod constrained_payment;

/// Aura attachment legality and the relationships effects bind to Auras.
mod aura_bindings;

mod artifact_animation;
