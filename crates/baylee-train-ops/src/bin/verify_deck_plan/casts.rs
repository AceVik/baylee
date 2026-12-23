//! Check denominators in the public per-game summaries. The private hands
//! and exact links are available only in the producer's in-memory replay.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

mod hand;
mod sources;
mod subtype;
use hand::SubtypeHand;
use sources::SubtypeSources;
pub(super) use subtype::SubtypeBonus;

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ManaCast {
    #[serde(skip_serializing_if = "Option::is_none")]
    menus_with_match: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    menus_with_contrast: Option<u64>,
    casts_with_match: u64,
    unknown_copies: u64,
    unmatched_copies: u64,
    matched_copies: u64,
}

/// One table may contribute both seats and multiple deck lists.
#[derive(Default)]
pub(super) struct Spread {
    tables: BTreeSet<usize>,
    hits: BTreeSet<usize>,
    contrasts: BTreeSet<usize>,
    hit_games: usize,
    contrast_games: usize,
}

impl Spread {
    pub(super) fn note(&mut self, table: usize, game: ManaCast) {
        self.record(
            table,
            game.casts_with_match,
            game.menus_with_contrast.unwrap_or_default(),
        );
    }

    pub(super) fn note_subtype(&mut self, table: usize, game: SubtypeBonus) {
        self.record(table, game.casts_with_match, game.menus_with_contrast);
    }

    fn record(&mut self, table: usize, matches: u64, contrasts: u64) {
        self.tables.insert(table);
        if matches > 0 {
            self.hits.insert(table);
            self.hit_games += 1;
        }
        if contrasts > 0 {
            self.contrasts.insert(table);
            self.contrast_games += 1;
        }
    }

    pub(super) fn report_subtype(&self) {
        println!(
            "Static subtype bonuses in {} games across {} of {} tables.",
            self.hit_games,
            self.hits.len(),
            self.tables.len()
        );
        println!(
            "A known alternative without a bonus against the same source in {} games across {} tables.",
            self.contrast_games,
            self.contrasts.len()
        );
    }

    pub(super) fn report(&self, totals: &Totals) {
        println!(
            "Mana-value matches in {} games across {} of {} tables.",
            self.hit_games,
            self.hits.len(),
            self.tables.len()
        );
        if totals.has_menus() {
            println!(
                "A known alternative without a match in the same menu in {} games across {} tables.",
                self.contrast_games,
                self.contrasts.len()
            );
        }
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Totals {
    priority_menus: u64,
    menus_with_hand_casts: u64,
    legal_hand_casts: u64,
    missing_from_menu: u64,
    unsupported_casts: u64,
    unlinked_creatures: u64,
    linked_creatures: u64,
    casts_with_shared_type: u64,
    casts_with_entry_match: u64,
    partner_copies: u64,
    shared_type_copies: u64,
    unknown_entry_copies: u64,
    unmatched_entry_copies: u64,
    matched_entry_copies: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    mana_cast: Option<ManaCast>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subtype_bonus: Option<SubtypeBonus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subtype_sources: Option<SubtypeSources>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subtype_hand: Option<SubtypeHand>,
}

fn partition(total: u64, parts: &[u64]) -> bool {
    parts.iter().copied().try_fold(0_u64, u64::checked_add) == Some(total)
}

impl Totals {
    pub(super) fn has_mana_cast(&self) -> bool {
        self.mana_cast.is_some()
    }

    pub(super) fn has_menus(&self) -> bool {
        self.mana_cast.is_some_and(|m| m.menus_with_match.is_some())
    }

    pub(super) fn has_subtype_menus(&self) -> bool {
        self.subtype_bonus.is_some()
    }

    pub(super) fn has_subtype_sources(&self) -> bool {
        self.subtype_sources.is_some()
    }

    pub(super) fn has_subtype_hand(&self) -> bool {
        self.subtype_hand.is_some()
    }

    fn check(&self, rows: u32) -> Result<()> {
        ensure!(
            self.priority_menus <= u64::from(rows)
                && self.menus_with_hand_casts <= self.priority_menus
                && self.menus_with_hand_casts <= self.legal_hand_casts
                && (self.menus_with_hand_casts == 0) == (self.legal_hand_casts == 0)
                && partition(
                    self.legal_hand_casts,
                    &[
                        self.missing_from_menu,
                        self.unsupported_casts,
                        self.unlinked_creatures,
                        self.linked_creatures,
                    ]
                ),
            "inconsistent hand-cast coverage"
        );
        ensure!(
            self.linked_creatures <= self.partner_copies
                && (self.linked_creatures == 0) == (self.partner_copies == 0)
                && partition(
                    self.partner_copies,
                    &[
                        self.unknown_entry_copies,
                        self.unmatched_entry_copies,
                        self.matched_entry_copies,
                    ]
                ),
            "inconsistent cast partner counts"
        );
        let check_matches = |casts: u64, copies: u64| -> Result<()> {
            ensure!(
                casts <= self.linked_creatures
                    && casts <= copies
                    && (casts == 0) == (copies == 0)
                    && copies <= self.partner_copies - (self.linked_creatures - casts),
                "inconsistent matching cast counts"
            );
            Ok(())
        };
        check_matches(self.casts_with_shared_type, self.shared_type_copies)?;
        check_matches(self.casts_with_entry_match, self.matched_entry_copies)?;
        if let Some(bonus) = self.subtype_bonus {
            bonus.check_sources(self)?;
        }
        for axis in [self.mana_cast, self.subtype_bonus.map(ManaCast::from)]
            .into_iter()
            .flatten()
        {
            ensure!(
                partition(
                    self.partner_copies,
                    &[
                        axis.unknown_copies,
                        axis.unmatched_copies,
                        axis.matched_copies,
                    ]
                ),
                "inconsistent cast interaction partner counts"
            );
            check_matches(axis.casts_with_match, axis.matched_copies)?;
            match (axis.menus_with_match, axis.menus_with_contrast) {
                (Some(hits), Some(contrasts)) => ensure!(
                    hits <= self.menus_with_hand_casts
                        && hits <= axis.casts_with_match
                        && (hits == 0) == (axis.casts_with_match == 0)
                        && self.menus_with_hand_casts - hits
                            <= self.legal_hand_casts - axis.casts_with_match
                        && contrasts <= hits
                        && contrasts <= axis.unmatched_copies
                        && contrasts <= self.linked_creatures - axis.casts_with_match,
                    "inconsistent cast interaction menus"
                ),
                (None, None) => (),
                _ => anyhow::bail!("incomplete mana-cast menu counts"),
            }
        }
        if let Some(sources) = self.subtype_sources {
            sources.check(self)?;
        }
        if let Some(hand) = self.subtype_hand {
            hand.check(self)?;
        }
        Ok(())
    }

    pub(super) fn add(
        &mut self,
        value: &Value,
        rows: u32,
    ) -> Result<(Option<ManaCast>, Option<SubtypeBonus>)> {
        ensure!(
            value.is_object()
                && value.get("mana_cast").is_none_or(Value::is_object)
                && value.get("subtype_bonus").is_none_or(Value::is_object)
                && value.get("subtype_sources").is_none_or(Value::is_object)
                && value.get("subtype_hand").is_none_or(Value::is_object),
            "expected cast coverage objects"
        );
        let game: Self = serde_json::from_value(value.clone())?;
        game.check(rows)?;
        ensure!(
            self.mana_cast.is_none() || self.has_subtype_menus() == game.has_subtype_menus(),
            "mixed subtype bonus menu coverage"
        );
        ensure!(
            self.subtype_bonus.is_none()
                || self.has_subtype_sources() == game.has_subtype_sources(),
            "mixed subtype source coverage"
        );
        ensure!(
            self.subtype_sources.is_none() || self.has_subtype_hand() == game.has_subtype_hand(),
            "mixed subtype hand coverage"
        );
        let subtype_hand = game
            .subtype_hand
            .map(|delta| self.subtype_hand.unwrap_or_default().checked_add(delta))
            .transpose()?;
        let subtype_sources = game
            .subtype_sources
            .map(|delta| self.subtype_sources.unwrap_or_default().checked_add(delta))
            .transpose()?;
        let subtype_bonus = game
            .subtype_bonus
            .map(|delta| self.subtype_bonus.unwrap_or_default().checked_add(delta))
            .transpose()?;
        let mana_cast = if let Some(delta) = game.mana_cast {
            ensure!(
                ["menus_with_match", "menus_with_contrast"]
                    .iter()
                    .all(|key| value["mana_cast"].get(key).is_none_or(Value::is_u64)),
                "invalid mana-cast menu count"
            );
            ensure!(
                self.mana_cast.is_none() || self.has_menus() == game.has_menus(),
                "mixed mana-cast menu coverage"
            );
            let prior = self.mana_cast.unwrap_or_default();
            let sum = |a: u64, b: u64| {
                a.checked_add(b)
                    .ok_or_else(|| anyhow::anyhow!("mana-cast count overflow"))
            };
            Some(ManaCast {
                menus_with_match: delta
                    .menus_with_match
                    .map(|n| sum(prior.menus_with_match.unwrap_or_default(), n))
                    .transpose()?,
                menus_with_contrast: delta
                    .menus_with_contrast
                    .map(|n| sum(prior.menus_with_contrast.unwrap_or_default(), n))
                    .transpose()?,
                casts_with_match: sum(prior.casts_with_match, delta.casts_with_match)?,
                unknown_copies: sum(prior.unknown_copies, delta.unknown_copies)?,
                unmatched_copies: sum(prior.unmatched_copies, delta.unmatched_copies)?,
                matched_copies: sum(prior.matched_copies, delta.matched_copies)?,
            })
        } else {
            None
        };
        macro_rules! accumulate {
            ($($field:ident),+ $(,)?) => {
                Self { mana_cast, subtype_bonus, subtype_sources, subtype_hand, $($field: self.$field.checked_add(game.$field)
                    .ok_or_else(|| anyhow::anyhow!("cast count overflow for {}", stringify!($field)))?),+ }
            }
        }
        *self = accumulate!(
            priority_menus,
            menus_with_hand_casts,
            legal_hand_casts,
            missing_from_menu,
            unsupported_casts,
            unlinked_creatures,
            linked_creatures,
            casts_with_shared_type,
            casts_with_entry_match,
            partner_copies,
            shared_type_copies,
            unknown_entry_copies,
            unmatched_entry_copies,
            matched_entry_copies,
        );
        Ok((game.mana_cast, game.subtype_bonus))
    }
}

#[test]
fn menu_contrasts_need_an_additional_linked_cast_and_a_known_miss() -> Result<()> {
    let game = serde_json::to_value(Totals {
        priority_menus: 1,
        menus_with_hand_casts: 1,
        legal_hand_casts: 3,
        linked_creatures: 3,
        partner_copies: 3,
        unknown_entry_copies: 3,
        mana_cast: Some(ManaCast {
            casts_with_match: 2,
            matched_copies: 2,
            unmatched_copies: 1,
            menus_with_match: Some(1),
            menus_with_contrast: Some(1),
            ..Default::default()
        }),
        ..Default::default()
    })?;
    let mut totals = Totals::default();
    let mut spread = Spread::default();
    for table in [0, 0, 1] {
        spread.note(table, totals.add(&game, 1)?.0.unwrap());
    }
    assert_eq!(totals.mana_cast.unwrap().menus_with_match, Some(3));
    assert_eq!(totals.mana_cast.unwrap().menus_with_contrast, Some(3));
    assert_eq!((spread.hit_games, spread.hits.len()), (3, 2));
    assert_eq!((spread.contrast_games, spread.contrasts.len()), (3, 2));
    for (field, n) in [
        ("menus_with_match", 0),
        ("menus_with_match", 2),
        ("menus_with_contrast", 2),
        ("casts_with_match", 3),
    ] {
        let mut bad = game.clone();
        bad["mana_cast"][field] = n.into();
        assert!(totals.add(&bad, 1).is_err());
    }
    let mut bad = game.clone();
    bad["mana_cast"]["unknown_copies"] = 1.into();
    bad["mana_cast"]["unmatched_copies"] = 0.into();
    assert!(totals.add(&bad, 1).is_err());
    let mut bad = game.clone();
    bad["linked_creatures"] = 2.into();
    bad["unlinked_creatures"] = 1.into();
    assert!(totals.add(&bad, 1).is_err());
    let mut bad = game;
    bad["mana_cast"]["menus_with_match"] = Value::Null;
    bad["mana_cast"]["menus_with_contrast"] = Value::Null;
    assert!(Totals::default().add(&bad, 1).is_err());
    Ok(())
}

#[test]
fn check_cast_and_copy_denominators_before_summing() -> Result<()> {
    let mut totals = Totals::default();
    let mut game = serde_json::to_value(Totals {
        priority_menus: 2,
        menus_with_hand_casts: 1,
        legal_hand_casts: 3,
        linked_creatures: 2,
        missing_from_menu: 1,
        casts_with_entry_match: 1,
        partner_copies: 4,
        matched_entry_copies: 2,
        unknown_entry_copies: 2,
        ..Default::default()
    })?;
    totals.add(&game, 3)?;
    totals.add(&game, 2)?;
    assert_eq!(totals.legal_hand_casts, 6);
    assert_eq!(totals.unknown_entry_copies, 4);
    let mut mana = game.clone();
    mana["mana_cast"] = serde_json::json!({
        "casts_with_match":1,"unknown_copies":1,"unmatched_copies":1,"matched_copies":2
    });
    let mut joint = Totals::default();
    joint.add(&mana, 2)?;
    joint.add(&mana, 2)?;
    assert_eq!(joint.mana_cast.unwrap().matched_copies, 4);
    for (field, n) in [
        ("casts_with_match", 0),
        ("casts_with_match", 3),
        ("unknown_copies", u64::MAX),
        ("unmatched_copies", 0),
        ("extra", 0),
    ] {
        let mut bad = mana.clone();
        bad["mana_cast"][field] = n.into();
        assert!(joint.add(&bad, 2).is_err(), "{field}");
    }
    for invalid in [
        Value::Null,
        serde_json::json!({"matched_copies":2}),
        serde_json::json!([1, 1, 1, 2]),
    ] {
        mana["mana_cast"] = invalid;
        assert!(joint.add(&mana, 2).is_err());
    }
    assert!(totals.add(&game, 1).is_err());
    for (field, n) in [
        ("unmatched_entry_copies", 1),
        ("missing_from_menu", u64::MAX),
        ("casts_with_entry_match", 0),
        ("shared_type_copies", 1),
        ("legal_hand_casts", 2),
    ] {
        let original = game[field].take();
        game[field] = n.into();
        assert!(totals.add(&game, 2).is_err(), "{field}");
        game[field] = original;
    }
    Ok(())
}
