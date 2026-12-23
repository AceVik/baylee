//! Priority menus with recognized sources in hand, irrespective of the board.
use super::Totals;
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SubtypeHand {
    menus_with_source: u64,
    source_copies: u64,
    menus_with_legal: u64,
    legal_copies: u64,
    menus_with_candidate: u64,
    candidate_copies: u64,
}

/// Every menu lost to a filter must account for at least one lost copy.
fn subset((menus, copies): (u64, u64), (kept, remaining): (u64, u64)) -> bool {
    kept <= menus && remaining <= copies && menus - kept <= copies - remaining
}

impl SubtypeHand {
    pub(super) fn check(self, game: &Totals) -> Result<()> {
        let visible = (self.menus_with_source, self.source_copies);
        let legal = (self.menus_with_legal, self.legal_copies);
        let candidates = (self.menus_with_candidate, self.candidate_copies);
        ensure!(
            game.has_subtype_sources()
                && visible.0 <= game.priority_menus
                && [visible, legal, candidates]
                    .into_iter()
                    .all(|(m, c)| m <= c && (m == 0) == (c == 0))
                && subset(visible, legal)
                && subset(legal, candidates)
                && subset((game.menus_with_hand_casts, game.legal_hand_casts), legal),
            "inconsistent subtype hand menus"
        );
        // The parent has verified the partition of legal hand casts.
        // An omitted or misaligned source cannot have a linked candidate.
        ensure!(
            self.candidate_copies <= game.linked_creatures + game.unlinked_creatures
                && self.legal_copies <= game.legal_hand_casts - game.unsupported_casts
                && self.legal_copies - self.candidate_copies
                    <= game.missing_from_menu + game.unlinked_creatures,
            "inconsistent subtype hand copies"
        );
        Ok(())
    }

    pub(super) fn checked_add(self, game: Self) -> Result<Self> {
        let sum = |a: u64, b: u64| a.checked_add(b).context("subtype hand count overflow");
        Ok(Self {
            menus_with_source: sum(self.menus_with_source, game.menus_with_source)?,
            source_copies: sum(self.source_copies, game.source_copies)?,
            menus_with_legal: sum(self.menus_with_legal, game.menus_with_legal)?,
            legal_copies: sum(self.legal_copies, game.legal_copies)?,
            menus_with_candidate: sum(self.menus_with_candidate, game.menus_with_candidate)?,
            candidate_copies: sum(self.candidate_copies, game.candidate_copies)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn game() -> Value {
        let mut game = json!(Totals::default());
        game["priority_menus"] = json!(3);
        game["menus_with_hand_casts"] = json!(2);
        game["legal_hand_casts"] = json!(3);
        game["missing_from_menu"] = json!(1);
        game["unlinked_creatures"] = json!(2);
        for key in ["mana_cast", "subtype_bonus"] {
            game[key] = json!({
                "casts_with_match":0,"unknown_copies":0,"unmatched_copies":0,"matched_copies":0,
                "menus_with_match":0,"menus_with_contrast":0
            });
        }
        game["subtype_sources"] = json!({
            "menus_with_source":0,"source_copies":0,"menus_with_cast":0,"menus_with_alternatives":0
        });
        game["subtype_hand"] = json!({
            "menus_with_source":3,"source_copies":4,"menus_with_legal":2,
            "legal_copies":3,"menus_with_candidate":1,"candidate_copies":2
        });
        game
    }

    #[test]
    fn hand_counts_require_no_board_partner_and_fail_atomically() -> Result<()> {
        let mut totals = Totals::default();
        totals.add(&game(), 3)?;
        totals.add(&game(), 3)?;
        let before = json!(&totals);
        assert_eq!(before["subtype_hand"]["candidate_copies"], 4);
        for (field, n) in [
            ("menus_with_source", 4),
            ("source_copies", 3),
            ("menus_with_legal", 1),
            ("legal_copies", 2),
            ("menus_with_candidate", 0),
            ("candidate_copies", 3),
            ("source_copies", u64::MAX),
            ("extra", 1),
        ] {
            let mut bad = game();
            bad["subtype_hand"][field] = json!(n);
            assert!(totals.add(&bad, 3).is_err(), "{field}");
        }
        for invalid in [Value::Null, json!({"menus_with_source":1}), json!([])] {
            let mut bad = game();
            bad["subtype_hand"] = invalid;
            assert!(totals.add(&bad, 3).is_err());
        }
        assert_eq!(json!(&totals), before);
        Ok(())
    }
}
