//! The critic's deal split, as `tools/trainer/critic5/crossfit.py` computes it.
//!
//! The trainer decides a game's split at run time from its deal: the key is a
//! SHA-256 of the deal's seed and its seats' decks; the game hold-out (the
//! gate) is one deal in `hold` by a hash of that key, the calibration split
//! `calibration_share` percent of the rest, the fit everything else. A pack
//! only carries the frames; this module names what the trainer will make of
//! them, so the manifest can count games per split and `check` can show that
//! no deal lands in two of them. Cross-checked against the Python in the
//! tests (`tests::the_python_values`).

use sha2::{Digest as _, Sha256};

/// Which part of the data a deal belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Split {
    /// Trained on.
    Train,
    /// Kept for the Platt layer; neither trained on nor the gate.
    Calibration,
    /// The game hold-out: the gate.
    Gate,
}

impl Split {
    /// The word the manifest uses.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Calibration => "calibration",
            Self::Gate => "gate",
        }
    }
}

/// What the packs are cut for: the learner must run with the same two numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    /// One deal in `hold` is the gate (`--data DIR=W:HOLD:...`).
    pub hold: u64,
    /// Percent of the other deals that calibrate (`--calibration-share`).
    pub calibration_share: u64,
}

/// Lower-case hex of `bytes`.
#[must_use]
pub fn hex_of(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// SHA-256 of `text` in lower-case hex.
#[must_use]
pub fn sha256_hex(text: &str) -> String {
    hex_of(&Sha256::digest(text.as_bytes()))
}

/// `crossfit.deal_key`: the SHA-256 of `json.dumps([seed, sorted(decks)])`.
#[must_use]
pub fn deal_key(seed: u64, decks: &[String]) -> String {
    let mut sorted: Vec<&String> = decks.iter().collect();
    sorted.sort();
    let listed: Vec<String> = sorted
        .iter()
        .map(|deck| serde_json::Value::String((*deck).clone()).to_string())
        .collect();
    sha256_hex(&format!("[{seed}, [{}]]", listed.join(", ")))
}

/// The digest of `prefix | key` as the number the trainer takes modulo `m`.
fn modulo(prefix: &str, key: &str, m: u64) -> u64 {
    let digest = hex_of(&Sha256::digest(format!("{prefix}|{key}").as_bytes()));
    digest.bytes().fold(0, |rest, digit| {
        let value = u64::from((digit as char).to_digit(16).unwrap_or(0));
        (rest * 16 + value) % m
    })
}

/// `crossfit.fold_of`: `A` or `B`.
#[must_use]
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "the trainer reads the fold; here only the tests compare it"
    )
)]
pub fn fold_of(key: &str) -> char {
    if modulo("critic5-fold", key, 2) == 0 {
        'A'
    } else {
        'B'
    }
}

/// The split of the deal with `key`.
#[must_use]
pub fn split_of(key: &str, rule: Rule) -> Split {
    if rule.hold > 0 && modulo("critic5-hold", key, rule.hold) == 0 {
        Split::Gate
    } else if rule.hold > 0 && modulo("critic5-calibration", key, 100) < rule.calibration_share {
        Split::Calibration
    } else {
        Split::Train
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_the_python_one_whatever_the_deck_order() {
        let a = deal_key(99_200_001, &["live-standard-b".into(), "gen-a".into()]);
        let b = deal_key(99_200_001, &["gen-a".into(), "live-standard-b".into()]);
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        assert_ne!(
            a,
            deal_key(99_200_002, &["gen-a".into(), "live-standard-b".into()])
        );
    }

    #[test]
    fn the_three_splits_are_the_shares_asked_for() {
        let rule = Rule {
            hold: 8,
            calibration_share: 10,
        };
        let mut count = std::collections::BTreeMap::new();
        for seed in 0..40_000_u64 {
            let key = deal_key(
                seed,
                &[format!("d{}", seed % 97), format!("e{}", seed % 89)],
            );
            *count.entry(split_of(&key, rule)).or_insert(0_u32) += 1;
        }
        let share = |split| f64::from(count[&split]) / 40_000.0;
        assert!((share(Split::Gate) - 0.125).abs() < 0.01, "{count:?}");
        assert!(
            (share(Split::Calibration) - 0.0875).abs() < 0.01,
            "{count:?}"
        );
        assert!((share(Split::Train) - 0.7875).abs() < 0.015, "{count:?}");
    }

    #[test]
    fn without_a_hold_out_everything_trains() {
        let rule = Rule {
            hold: 0,
            calibration_share: 10,
        };
        assert_eq!(split_of(&deal_key(1, &[]), rule), Split::Train);
    }
}

#[cfg(test)]
mod python_values {
    use super::*;

    /// Values printed by `crossfit.deal_key`, `fold_of`, `hold_of(key, 8)` and
    /// `calibration_of` of the trainer (branch `claude/k2-w8`).
    #[test]
    fn the_python_values() {
        let rule = Rule {
            hold: 8,
            calibration_share: 10,
        };
        let decks = ["a".to_owned(), "b".to_owned()];
        let one = deal_key(1, &decks);
        assert_eq!(
            one,
            "5edb7a8f03653259662d06c7860eb788721151f58867dbc7d420d92afd7ca814"
        );
        assert_eq!(
            (fold_of(&one), split_of(&one, rule)),
            ('B', Split::Calibration)
        );
        let two = deal_key(2, &decks);
        assert_eq!(
            two,
            "8d3bd2218b2a03ae10161646ed0d0a33c33c91f3d4d43f001f38ea959f29c839"
        );
        assert_eq!((fold_of(&two), split_of(&two, rule)), ('B', Split::Gate));
        let three = deal_key(3, &decks);
        assert_eq!(
            three,
            "eba0427e87712e7f215232768c897979c5318cc11b1e7d08864171d7f9564c2b"
        );
        assert_eq!(
            (fold_of(&three), split_of(&three, rule)),
            ('B', Split::Train)
        );
        let empty = deal_key(7, &[]);
        assert_eq!(
            empty,
            "e6d67d0bf4ba8a5af65f1214019d0559ebb6b87ffac615d215756d59fb4dc1b5"
        );
        assert_eq!(fold_of(&empty), 'B');
        let five = deal_key(99_200_001, &["live-standard-b".into(), "gen-a".into()]);
        assert_eq!(
            five,
            "012a7b67d9116ac9de1cbaeef5c56052df4eed8b5ca17a3655bc647f632140aa"
        );
        assert_eq!((fold_of(&five), split_of(&five, rule)), ('A', Split::Train));
    }
}
