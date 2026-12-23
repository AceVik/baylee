//! Static subtype bonuses have complete menu counters from their first version.
use super::{ManaCast, Totals};
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SubtypeBonus {
    pub(crate) menus_with_match: u64,
    pub(crate) menus_with_contrast: u64,
    pub(crate) casts_with_match: u64,
    unknown_copies: u64,
    pub(super) unmatched_copies: u64,
    pub(super) matched_copies: u64,
}

impl From<SubtypeBonus> for ManaCast {
    fn from(value: SubtypeBonus) -> Self {
        Self {
            menus_with_match: Some(value.menus_with_match),
            menus_with_contrast: Some(value.menus_with_contrast),
            casts_with_match: value.casts_with_match,
            unknown_copies: value.unknown_copies,
            unmatched_copies: value.unmatched_copies,
            matched_copies: value.matched_copies,
        }
    }
}

impl SubtypeBonus {
    pub(super) fn check_sources(self, game: &Totals) -> Result<()> {
        ensure!(
            game.has_menus(),
            "subtype bonus requires complete mana menus"
        );
        let mana = game.mana_cast.context("missing mana counts")?;
        // A recognized trigger is the source's sole ability. A matching
        // static source cannot also be classified on either trigger axis.
        // Each contrast requires another spell against that same source.
        let static_pairs = self
            .matched_copies
            .checked_add(self.menus_with_contrast)
            .context("static bonus copy overflow")?;
        ensure!(
            static_pairs <= mana.unknown_copies
                && static_pairs <= game.unknown_entry_copies
                && mana
                    .matched_copies
                    .checked_add(game.matched_entry_copies)
                    .is_some_and(|n| n <= self.unknown_copies),
            "incompatible static bonus and trigger counts"
        );
        Ok(())
    }

    pub(super) fn checked_add(self, game: Self) -> Result<Self> {
        let sum = |a: u64, b: u64| a.checked_add(b).context("subtype bonus count overflow");
        Ok(Self {
            menus_with_match: sum(self.menus_with_match, game.menus_with_match)?,
            menus_with_contrast: sum(self.menus_with_contrast, game.menus_with_contrast)?,
            casts_with_match: sum(self.casts_with_match, game.casts_with_match)?,
            unknown_copies: sum(self.unknown_copies, game.unknown_copies)?,
            unmatched_copies: sum(self.unmatched_copies, game.unmatched_copies)?,
            matched_copies: sum(self.matched_copies, game.matched_copies)?,
        })
    }
}

#[test]
fn repeated_tables_and_impossible_static_sources() -> Result<()> {
    let hit = SubtypeBonus {
        menus_with_match: 1,
        menus_with_contrast: 1,
        casts_with_match: 1,
        matched_copies: 1,
        unmatched_copies: 1,
        unknown_copies: 0,
    };
    let mut spread = super::Spread::default();
    spread.note_subtype(0, hit);
    spread.note_subtype(0, hit);
    spread.note_subtype(
        1,
        SubtypeBonus {
            menus_with_contrast: 0,
            ..hit
        },
    );
    spread.note_subtype(2, SubtypeBonus::default());
    assert_eq!(spread.tables.len(), 3);
    assert_eq!((spread.hit_games, spread.hits.len()), (3, 2));
    assert_eq!((spread.contrast_games, spread.contrasts.len()), (2, 1));

    let game = serde_json::to_value(Totals {
        priority_menus: 1,
        menus_with_hand_casts: 1,
        legal_hand_casts: 2,
        linked_creatures: 2,
        partner_copies: 2,
        unknown_entry_copies: 2,
        mana_cast: Some(ManaCast {
            menus_with_match: Some(0),
            menus_with_contrast: Some(0),
            unknown_copies: 2,
            ..Default::default()
        }),
        subtype_bonus: Some(hit),
        ..Default::default()
    })?;
    let mut totals = Totals::default();
    totals.add(&game, 1)?;
    let before = serde_json::to_value(&totals)?;
    for (field, n) in [
        ("menus_with_match", 0),
        ("menus_with_contrast", 2),
        ("casts_with_match", 2),
        ("matched_copies", u64::MAX),
        ("unmatched_copies", 0),
        ("unknown_copies", 1),
        ("extra", 0),
    ] {
        let mut bad = game.clone();
        bad["subtype_bonus"][field] = n.into();
        assert!(totals.add(&bad, 1).is_err(), "{field}");
    }
    let mut bad = game.clone();
    bad["mana_cast"]["unknown_copies"] = 1.into();
    bad["mana_cast"]["unmatched_copies"] = 1.into();
    assert!(totals.add(&bad, 1).is_err());
    let mut bad = game;
    bad["unknown_entry_copies"] = 1.into();
    bad["unmatched_entry_copies"] = 1.into();
    assert!(totals.add(&bad, 1).is_err());
    assert_eq!(serde_json::to_value(&totals)?, before);
    let full = SubtypeBonus {
        menus_with_contrast: u64::MAX,
        ..hit
    };
    assert!(full.checked_add(hit).is_err());
    Ok(())
}
