//! Which shipped Mana-AI net each house generation pays with.
//!
//! The house chairs pay with the net built into the binary
//! (`baylee_mana_net::model::EMBEDDED`) wherever the host's
//! `BAYLEE_MANA_PAYMENT` says `net`, the default. The net is part of how the
//! house plays, so it is part of the house's identity: the execution identity
//! says `standard-house-{generation}` (`baylee_protocol::execution`), and
//! [`NETS`] pins each generation from [`AIProfile::MANA_NET_P7`] on to the
//! net it ships. A new net is a new generation: the test below fails while
//! the embedded net is not the newest row's.
//!
//! **What it does not say.** A host whose operator set
//! `BAYLEE_MANA_PAYMENT=heuristic` or `off` still advertises the generation,
//! and so the net, though the planner pays there. The identity is a
//! compile-time contract the gateway compares byte for byte with its own
//! (`engine/execution.rs`), so a host-side setting cannot change it without
//! the gateway knowing every host's setting.
//!
//! Tower plays its own frozen generation (`baylee_tower::v2::generation`,
//! `tower-house-{n}`), which this table does not cover, though its house
//! pays with the same net.

use baylee_core::preset::AIProfile;

/// A shipped net, as [`baylee_mana_net::model::ModelId`] names it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HouseNet {
    /// The first house generation that pays with it.
    pub generation: u16,
    /// Its format: 2 for `BMN2`, 3 for `BMN3`.
    pub format: u8,
    /// FNV-1a 64 of the file (its `.bmn.sum` sidecar, `MODEL_SUM`).
    pub sum: u64,
}

/// Every net the house shipped from [`AIProfile::MANA_NET_P7`] on, oldest
/// first. **History: never edit a row.** A new net gets a new row and a new
/// house generation ([`AIProfile::GENERATION`]). The test holds the rows
/// ordered and the newest one to the embedded net; a row edited in place
/// would pass it, so that much is this convention and review.
pub const NETS: &[HouseNet] = &[HouseNet {
    generation: AIProfile::MANA_NET_P7,
    format: 3,
    sum: 0xa96d_dc40_ac4a_db46,
}];

/// The net the house of `generation` pays with, or `None` for a generation
/// before the nets were pinned ([`AIProfile::MANA_NET_P7`]) or after this
/// build's ([`AIProfile::GENERATION`]): a newer build may ship another net,
/// which this one cannot name.
#[must_use]
pub fn of_generation(generation: u16) -> Option<HouseNet> {
    if generation > AIProfile::GENERATION {
        return None;
    }
    NETS.iter()
        .rev()
        .find(|net| net.generation <= generation)
        .copied()
}

/// The net of an execution identity's `ai` label, `standard-house-{n}` (a
/// challenge, a record or a connected engine): `None` for a label of another
/// shape, a Tower house, or a generation before the pins.
#[must_use]
pub fn of_label(ai: &str) -> Option<HouseNet> {
    let generation = ai.strip_prefix("standard-house-")?;
    if generation.starts_with('+') {
        return None;
    }
    of_generation(generation.parse().ok()?)
}

/// The net this build's house pays with.
#[must_use]
pub fn current() -> Option<HouseNet> {
    of_generation(AIProfile::GENERATION)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_mana_net::model::{self, Model};

    /// The guard: the net built into the binary is the newest row's, by its
    /// bytes, its sidecar and the model the house loads. A changed net fails
    /// here until it has its own row and house generation.
    #[test]
    fn the_embedded_net_is_the_current_generations() {
        let newest = *NETS.last().expect("a pinned net");
        let bytes = model::checksum(model::EMBEDDED);
        assert_eq!(
            model::parse_sum(model::EMBEDDED_SUM),
            Some(bytes),
            "the sidecar states the embedded bytes' sum"
        );
        let loaded = Model::embedded().expect("the shipped net loads").id();
        assert_eq!(
            (loaded.version, loaded.sum),
            (newest.format, newest.sum),
            "the shipped Mana-AI net changed: add a row to `NETS` with a new \
             house generation (`AIProfile::GENERATION`), never edit a row"
        );
        assert_eq!(current(), Some(newest));
        assert!(
            newest.generation <= AIProfile::GENERATION,
            "the newest net's generation is played"
        );
    }

    /// Rows only grow: each a later generation and another net.
    #[test]
    fn rows_are_ordered_and_distinct() {
        for pair in NETS.windows(2) {
            assert!(pair[0].generation < pair[1].generation, "{pair:?}");
            assert_ne!(pair[0].sum, pair[1].sum, "{pair:?}");
        }
        assert_eq!(NETS[0].generation, AIProfile::MANA_NET_P7);
    }

    #[test]
    fn a_label_names_its_generations_net() {
        let p7 = NETS[0];
        assert_eq!(of_label("standard-house-36"), Some(p7));
        assert_eq!(
            of_label(&format!("standard-house-{}", AIProfile::GENERATION)),
            current()
        );
        assert_eq!(of_label("standard-house-35"), None, "before the pins");
        assert_eq!(
            of_label(&format!("standard-house-{}", AIProfile::GENERATION + 1)),
            None,
            "a newer build's net is not known here"
        );
        for other in [
            "tower-house-36",
            "standard-house-",
            "standard-house-+36",
            "standard-house-36x",
            "house@test",
        ] {
            assert_eq!(of_label(other), None, "{other}");
        }
    }
}
