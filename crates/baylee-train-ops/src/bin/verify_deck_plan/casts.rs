//! Check denominators in the public per-game summaries. The private hands
//! and exact links are available only in the producer's in-memory replay.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
}

fn partition(total: u64, parts: &[u64]) -> bool {
    parts.iter().copied().try_fold(0_u64, u64::checked_add) == Some(total)
}

impl Totals {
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
        for (casts, copies) in [
            (self.casts_with_shared_type, self.shared_type_copies),
            (self.casts_with_entry_match, self.matched_entry_copies),
        ] {
            ensure!(
                casts <= self.linked_creatures
                    && casts <= copies
                    && (casts == 0) == (copies == 0)
                    && copies <= self.partner_copies - (self.linked_creatures - casts),
                "inconsistent matching cast counts"
            );
        }
        Ok(())
    }

    pub(super) fn add(&mut self, value: &Value, rows: u32) -> Result<()> {
        let game: Self = serde_json::from_value(value.clone())?;
        game.check(rows)?;
        macro_rules! accumulate {
            ($($field:ident),+ $(,)?) => {
                Self { $($field: self.$field.checked_add(game.$field)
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
        Ok(())
    }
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
