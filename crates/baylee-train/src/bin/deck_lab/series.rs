//! A new exploration starts from the selected deck of the last finished
//! trial. A tried edit is not a negative label. Never pool its outcomes
//! with the next comparison.

use super::{Designer, Feedback, List, load};
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Default, Deserialize, Serialize)]
pub(super) struct Series {
    previous_result_sha256: Option<String>,
    attempted: BTreeSet<(String, String)>,
}

impl Series {
    pub fn tried(&self, cut: &str, add: &str) -> bool {
        self.attempted.iter().any(|(a, b)| a == cut && b == add)
    }

    pub fn resume(&mut self, dir: &Path, design: &Designer<'_>) -> Result<(List, Feedback)> {
        let bytes = fs::read(dir.join("result.json")).context("read complete trial")?;
        let report: Value = serde_json::from_slice(&bytes)?;
        let selected = design.checked(&load(&dir.join("selected.txt"), design.format)?)?;
        let digest = selected.hash();
        ensure!(
            report["schema"] == "deck_lab_v1"
                && report["format"] == design.format.as_str()
                && report["selected_hash"] == digest,
            "previous trial and selected deck disagree"
        );
        let recent = self.extend(&report, &digest)?;
        self.previous_result_sha256 = Some(baylee_train_ops::files::hex(&Sha256::digest(bytes)));
        Ok((selected, recent))
    }

    fn extend(&mut self, r: &Value, selected: &str) -> Result<Feedback> {
        ensure!(
            r["comparison_kind"] == "edits"
                && r["swaps"].as_array().is_some_and(|s| s.len() == 1)
                && r["comparison"]["unclean_games"] == 0
                && (r.get("confirmation").is_none() || r["confirmation"]["unclean_games"] == 0),
            "continuation requires a clean single-swap trial"
        );
        if r["decision"] == "confirmed_offline" {
            ensure!(
                r["proposal"]["deck_hash"] == selected && r["confirmation"]["unclean_games"] == 0,
                "missing confirmed proposal"
            );
            // The deck changed. The previous version's record no longer applies.
            self.attempted.clear();
            return Ok(Feedback::default());
        }
        ensure!(
            r["decision"] == "keep_unconfirmed" && r["base"]["deck_hash"] == selected,
            "expected a retained baseline or a confirmed proposal"
        );
        if let Some(history) = r.get("series") {
            *self = serde_json::from_value(history.clone())?;
        }
        let swap = &r["swaps"][0];
        let cut = swap["remove"].as_str().context("missing cut")?;
        let add = swap["add"].as_str().context("missing addition")?;
        ensure!(
            self.attempted.insert((cut.to_owned(), add.to_owned())),
            "repeated swap in previous result"
        );
        Ok(serde_json::from_value(r["recent"].clone())?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn continuation_is_scoped_to_the_selected_version() -> Result<()> {
        let mut history = Series::default();
        let mut report = json!({
            "comparison_kind":"edits", "decision":"keep_unconfirmed",
            "swaps":[{"remove":"A","add":"B"}], "comparison":{"unclean_games":0},
            "base":{"deck_hash":"first"}, "proposal":{"deck_hash":"second"},
            "recent":Feedback::default()
        });
        assert!(history.extend(&report, "second").is_err());
        history.extend(&report, "first")?;
        assert!(history.tried("A", "B"));
        assert!(!history.tried("B", "A"));
        report["series"] = json!(history);
        report["swaps"][0]["add"] = json!("C");
        let mut next = Series::default();
        next.extend(&report, "first")?;
        assert!(next.tried("A", "B") && next.tried("A", "C"));
        report["decision"] = json!("confirmed_offline");
        assert!(next.extend(&report, "second").is_err());
        report["confirmation"] = json!({"unclean_games":1});
        assert!(next.extend(&report, "second").is_err());
        report["confirmation"]["unclean_games"] = json!(0);
        next.extend(&report, "second")?;
        assert!(next.attempted.is_empty());
        Ok(())
    }
}
