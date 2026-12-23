//! A source is counted once per copy and menu, even without a cast.
//! Interaction counts instead count the same copy once per linked spell.
use super::Totals;
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SubtypeSources {
    menus_with_source: u64,
    source_copies: u64,
    menus_with_cast: u64,
    menus_with_alternatives: u64,
}

impl SubtypeSources {
    pub(super) fn check(self, game: &Totals) -> Result<()> {
        let bonus = game
            .subtype_bonus
            .context("sources require subtype bonus counts")?;
        let mana = game.mana_cast.context("sources require mana counts")?;
        let casts = self.menus_with_cast;
        let alternatives = self.menus_with_alternatives;
        let hits = bonus.menus_with_match;
        ensure!(
            self.menus_with_source <= game.priority_menus
                && self.menus_with_source <= self.source_copies
                && (self.menus_with_source == 0) == (self.source_copies == 0)
                && casts <= self.menus_with_source
                && casts <= game.menus_with_hand_casts
                && alternatives <= casts
                && hits <= casts
                && bonus.menus_with_contrast <= alternatives,
            "inconsistent subtype source menus"
        );

        // Each no-hit menu needs a miss. A contrast needs another spell
        // in a hit menu. Alternatives beyond all hit menus need a second
        // miss in a no-hit menu. These three sets of casts are disjoint.
        // All menu counts are bounded by the validated u32 row count.
        let misses = casts - hits + bonus.menus_with_contrast + alternatives.saturating_sub(hits);
        let minimum_casts = bonus
            .casts_with_match
            .checked_add(misses)
            .context("subtype source cast overflow")?
            .max(casts + alternatives);
        ensure!(
            minimum_casts <= game.linked_creatures
                && game.menus_with_hand_casts - casts <= game.legal_hand_casts - minimum_casts,
            "insufficient creature casts for subtype source menus"
        );
        // A static source cannot also be a sole triggered ability.
        let pairs = bonus
            .matched_copies
            .checked_add(misses)
            .context("subtype source pair overflow")?
            .max(casts + alternatives);
        ensure!(
            pairs - bonus.matched_copies <= bonus.unmatched_copies
                && pairs <= game.unknown_entry_copies
                && pairs <= mana.unknown_copies,
            "insufficient static source pairs"
        );

        // Reserve one copy in every source menu. All extra copies could
        // be in the menu with the most matching spells. Without alternatives
        // no copy can match twice in its menu.
        let extra = u128::from(self.source_copies - self.menus_with_source);
        let matched = u128::from(bonus.casts_with_match);
        let limit = if alternatives == 0 {
            u128::from(hits) + extra
        } else {
            matched + extra * (matched - u128::from(hits) + 1)
        };
        ensure!(
            u128::from(bonus.matched_copies) <= limit,
            "too few subtype source copies"
        );
        Ok(())
    }

    pub(super) fn checked_add(self, game: Self) -> Result<Self> {
        let sum = |a: u64, b: u64| a.checked_add(b).context("subtype source count overflow");
        Ok(Self {
            menus_with_source: sum(self.menus_with_source, game.menus_with_source)?,
            source_copies: sum(self.source_copies, game.source_copies)?,
            menus_with_cast: sum(self.menus_with_cast, game.menus_with_cast)?,
            menus_with_alternatives: sum(
                self.menus_with_alternatives,
                game.menus_with_alternatives,
            )?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn game() -> Value {
        let mut game = json!(Totals::default());
        game["priority_menus"] = json!(2);
        game["menus_with_hand_casts"] = json!(1);
        for field in [
            "legal_hand_casts",
            "linked_creatures",
            "partner_copies",
            "unknown_entry_copies",
        ] {
            game[field] = json!(2);
        }
        game["mana_cast"] = json!({
            "casts_with_match":0,"unknown_copies":2,"unmatched_copies":0,"matched_copies":0,
            "menus_with_match":0,"menus_with_contrast":0
        });
        game["subtype_bonus"] = json!({
            "casts_with_match":1,"unknown_copies":0,"unmatched_copies":1,"matched_copies":1,
            "menus_with_match":1,"menus_with_contrast":1
        });
        game["subtype_sources"] = json!({
            "menus_with_source":2,"source_copies":3,"menus_with_cast":1,"menus_with_alternatives":1
        });
        game
    }

    #[test]
    fn sources_without_casts_count_once_per_copy_and_menu() -> Result<()> {
        let mut totals = Totals::default();
        let mut game = game();
        totals.add(&game, 2)?;
        // Two legal choices against the same source can both miss.
        game["subtype_bonus"] = json!({
            "casts_with_match":0,"unknown_copies":0,"unmatched_copies":2,"matched_copies":0,
            "menus_with_match":0,"menus_with_contrast":0
        });
        totals.add(&game, 2)?;
        let before = json!(&totals);
        assert_eq!(
            before["subtype_sources"],
            json!({
                "menus_with_source":4,"source_copies":6,"menus_with_cast":2,"menus_with_alternatives":2
            })
        );
        game["subtype_sources"]["source_copies"] = json!(u64::MAX);
        assert!(totals.add(&game, 2).is_err());
        assert_eq!(json!(&totals), before);
        Ok(())
    }

    #[test]
    fn source_denominators_are_checked_before_summing() -> Result<()> {
        let mut totals = Totals::default();
        totals.add(&game(), 2)?;
        let before = json!(&totals);
        for (field, n) in [
            ("menus_with_source", 3),
            ("menus_with_source", 0),
            ("source_copies", 1),
            ("menus_with_cast", 2),
            ("menus_with_cast", 0),
            ("menus_with_alternatives", 0),
            ("menus_with_alternatives", 2),
            ("extra", 1),
        ] {
            let mut bad = game();
            bad["subtype_sources"][field] = json!(n);
            assert!(totals.add(&bad, 2).is_err(), "{field}");
        }
        for invalid in [
            Value::Null,
            json!([2, 3, 1, 1]),
            json!({"menus_with_cast":1}),
        ] {
            let mut bad = game();
            bad["subtype_sources"] = invalid;
            assert!(totals.add(&bad, 2).is_err());
        }
        let mut bad = game();
        bad["subtype_bonus"]["menus_with_contrast"] = json!(0);
        bad["subtype_bonus"]["casts_with_match"] = json!(2);
        bad["subtype_bonus"]["matched_copies"] = json!(2);
        bad["subtype_bonus"]["unmatched_copies"] = json!(0);
        bad["subtype_sources"]["source_copies"] = json!(2);
        bad["subtype_sources"]["menus_with_alternatives"] = json!(0);
        assert!(totals.add(&bad, 2).is_err());
        assert_eq!(json!(&totals), before);
        bad["subtype_sources"]["menus_with_alternatives"] = json!(1);
        totals.add(&bad, 2)?;
        Ok(())
    }
}
