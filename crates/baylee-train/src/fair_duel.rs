//! Build a host-side duel plan from independently frozen inputs. The host
//! keeps the schedule private. Only the public table name goes to the players.
use crate::deals4::{Deal, DeckSchedule};
use anyhow::{Result, ensure};
use baylee_core::preset::HouseRules;
use baylee_engine::rng::GameRng;
use baylee_train_ops::evaluation::fair_duel::{Format, Plan, Table};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[cfg(feature = "deck-lab")]
pub mod admission;

/// One format, with the deck order and sample size fixed before play.
#[derive(Clone, Copy)]
pub struct Block<'a> {
    /// Registration format of all decks in the pool.
    pub format: Format,
    /// Digests of the verified deck contents, in round-robin order.
    pub decks: &'a [[u8; 32]],
    /// Independent, reserved shuffles. One per table, shared across profiles.
    pub shuffles: &'a [u64],
}

/// The public run number must be allocated independently of the shuffles.
/// Use the global index into the plan for both profiles and both seat swaps
/// when calling the host's `Session::describe`.
#[must_use]
pub fn table_id(public_run: u32, index: usize) -> String {
    format!("baylee/fair-duel/v1/{public_run}/{index}")
}

/// Derive a registration from the frozen protocol digest, deck pools,
/// excluded seed registry, shuffles and host settings. The caller must pin
/// the result independently before play, then regenerate it for verification.
/// The protocol covers the build, model, search, opponents, limits and data
/// provenance. This function cannot establish their authenticity or legality.
///
/// # Errors
/// Rejects missing or unordered formats, duplicate decks within a pool,
/// missing identities, reused shuffles and incompatible ranked settings.
pub fn register(
    public_run: u32,
    protocol: [u8; 32],
    blocks: [Block<'_>; 3],
    excluded: &BTreeSet<u64>,
) -> Result<Plan> {
    let rules = HouseRules::ranked();
    ensure!(
        rules.starting_player.is_none()
            && rules.challenge_policy_seed.is_none()
            && !rules.two_headed_giant,
        "unexpected ranked duel settings"
    );
    ensure!(protocol != [0; 32], "missing protocol digest");
    let mut digest = Sha256::new();
    digest.update(b"baylee/fair-duel/registration/v1\0");
    digest.update(protocol);
    digest.update(public_run.to_le_bytes());
    digest.update(rules.rules_revision.to_le_bytes());
    digest.update(baylee_ai::POLICY_SEED_VERSION.to_le_bytes());
    digest.update(u64::try_from(excluded.len())?.to_le_bytes());
    for seed in excluded {
        digest.update(seed.to_le_bytes());
    }

    let mut tables = Vec::new();
    let mut seen = BTreeSet::new();
    let formats = [Format::Standard, Format::Highlander, Format::Commander];
    for (block, format) in blocks.into_iter().zip(formats) {
        ensure!(
            block.format == format && !block.shuffles.is_empty(),
            "wrong or empty duel block"
        );
        let pool = block.decks;
        DeckSchedule::RoundRobin.check(2, pool.len())?;
        ensure!(
            !pool.contains(&[0; 32]) && pool.iter().collect::<BTreeSet<_>>().len() == pool.len(),
            "duplicate or missing deck digest"
        );
        // The schema fixes format order. Lengths also bind the unused part
        // of a pool when the sample ends before the first full rotation.
        digest.update(u64::try_from(pool.len())?.to_le_bytes());
        for deck in pool {
            digest.update(deck);
        }
        digest.update(u64::try_from(block.shuffles.len())?.to_le_bytes());
        for (index, &seed) in block.shuffles.iter().enumerate() {
            ensure!(
                !excluded.contains(&seed) && seen.insert(seed),
                "reused duel shuffle"
            );
            let deal = Deal::of(
                DeckSchedule::RoundRobin,
                u64::try_from(index)? * 2,
                2,
                pool.len(),
            );
            let decks = [pool[deal.decks[0]], pool[deal.decks[1]]];
            let id = table_id(public_run, tables.len());
            let house_seeds = [0, 1].map(|seat| baylee_ai::policy_seed(&id, seat));
            // Reflect the engine's first draw. Never force starting_player
            // in the actual preset, which would advance the RNG differently.
            let starting_seat = u8::try_from(GameRng::new(seed).below(2))?;
            digest.update(seed.to_le_bytes());
            digest.update([starting_seat]);
            for value in house_seeds {
                digest.update(value.to_le_bytes());
            }
            for deck in decks {
                digest.update(deck);
            }
            tables.push(Table {
                format,
                seed,
                house_seeds,
                starting_seat,
                decks,
            });
        }
    }
    Ok(Plan {
        registration: digest.finalize().into(),
        tables,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::decks::{preset_for, probe_deck};
    use baylee_core::generated::index::{CYLIAN_ELF, GRIZZLY_BEARS};
    use baylee_engine::state::GameState;

    const DECKS: [[u8; 32]; 3] = [[1; 32], [2; 32], [3; 32]];
    fn blocks() -> [Block<'static>; 3] {
        [
            Block {
                format: Format::Standard,
                decks: &DECKS,
                shuffles: &[1, 2, 3, 4, 5, 6],
            },
            Block {
                format: Format::Highlander,
                decks: &DECKS,
                shuffles: &[7],
            },
            Block {
                format: Format::Commander,
                decks: &DECKS,
                shuffles: &[8],
            },
        ]
    }

    #[test]
    fn physical_seats_match_the_deal_and_engine_setup() -> Result<()> {
        let plan = register(42, [1; 32], blocks(), &BTreeSet::new())?;
        assert_eq!(plan.tables.len(), 8);
        let a = probe_deck(CYLIAN_ELF, 4, 60).unwrap();
        let b = probe_deck(GRIZZLY_BEARS, 4, 60).unwrap();
        for (index, table) in plan.tables.iter().enumerate() {
            let mut preset = preset_for(table.seed, &a, &b);
            preset.house_rules = HouseRules::ranked();
            let state = GameState::from_preset(&preset, &baylee_gamehost::RegistryLookup)?;
            assert_eq!(state.starting_player.get(), table.starting_seat);
            let local = if index < 6 { index } else { 0 };
            for seat in 0..2 {
                let deal = Deal::of(DeckSchedule::RoundRobin, (2 * local + seat) as u64, 2, 3);
                assert_eq!(table.decks[seat], DECKS[deal.focal_deck()]);
                assert_eq!(
                    table.house_seeds[seat],
                    baylee_ai::policy_seed(&table_id(42, index), u8::try_from(seat)?)
                );
            }
        }
        Ok(())
    }

    #[test]
    fn registration_binds_private_inputs_without_changing_the_public_policy_seed() -> Result<()> {
        let empty = BTreeSet::new();
        let original = register(42, [1; 32], blocks(), &empty)?;
        let mut changed = blocks();
        changed[2].shuffles = &[9];
        let other = register(42, [1; 32], changed, &empty)?;
        assert_ne!(original.registration, other.registration);
        assert_eq!(original.tables[7].house_seeds, other.tables[7].house_seeds);
        changed = blocks();
        changed[2].decks = &[[1; 32], [2; 32], [4; 32]];
        let unused = register(42, [1; 32], changed, &empty)?;
        assert_eq!(original.tables, unused.tables);
        assert_ne!(original.registration, unused.registration);
        for plan in [
            register(43, [1; 32], blocks(), &empty)?,
            register(42, [2; 32], blocks(), &empty)?,
            register(42, [1; 32], blocks(), &BTreeSet::from([20]))?,
        ] {
            assert_ne!(plan.registration, original.registration);
        }
        Ok(())
    }

    #[test]
    fn refuse_bad_pools_and_overlap_before_play() {
        let fails = |b| register(42, [1; 32], b, &BTreeSet::new()).is_err();
        let mut bad = blocks();
        bad.swap(0, 1);
        assert!(fails(bad));
        for decks in [&DECKS[..1], &[[1; 32], [1; 32]], &[[1; 32], [0; 32]]] {
            bad = blocks();
            bad[0].decks = decks;
            assert!(fails(bad));
        }
        for seeds in [&[][..], &[8][..], &[9, 9][..]] {
            bad = blocks();
            bad[1].shuffles = seeds;
            assert!(fails(bad));
        }
        assert!(register(42, [1; 32], blocks(), &BTreeSet::from([3])).is_err());
        assert!(register(42, [0; 32], blocks(), &BTreeSet::new()).is_err());
    }
}
