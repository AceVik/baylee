//! Which cards a saved deck revision is rated by. Central keeps a deck's
//! rating per account, format and card pool: a new sleeve, mat or name
//! advances the revision and leaves the rating where it was.
use super::{DeckDraft, play_commanders, play_rows};
use baylee_account::ranked::{Format, PoolEntry};
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// Two revisions, or two decks, with the same value share one rating.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RatedCards([u8; 32]);

impl RatedCards {
    pub(crate) fn of(format: Format, pool: &[PoolEntry]) -> Self {
        let mut hash = Sha256::new();
        hash.update(b"baylee/rated-cards/v1\0");
        hash.update(format.as_str());
        for entry in pool {
            hash.update(entry.card);
            hash.update(entry.copies.to_be_bytes());
        }
        Self(hash.finalize().into())
    }

    /// `None` for a draft that has no rating: another format, an unknown
    /// card or a list Central would not register.
    pub(crate) fn of_draft(draft: &DeckDraft) -> Option<Self> {
        let format: Format = draft.format.parse().ok()?;
        let registration = baylee_cards::ranked::registration(
            format.as_str(),
            &play_rows(&draft.cards).ok()?,
            &play_rows(&draft.sideboard).ok()?,
            &play_commanders(&draft.commanders).ok()?,
        )
        .ok()?;
        Some(Self::of(format, &rating_pool(&registration)))
    }
}

/// The card pool Central rates a registered deck by.
pub(crate) fn rating_pool(registration: &baylee_cards::ranked::Registration) -> Arc<[PoolEntry]> {
    baylee_cards::ranked::rating_pool(registration)
        .into_iter()
        .map(|(card, copies)| PoolEntry { card, copies })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::advent::Equipment;

    #[test]
    fn only_the_format_and_the_cards_decide_which_rating_a_draft_has() {
        let draft = DeckDraft {
            name: "Lantern".into(),
            format: "standard".into(),
            cards: vec!["59 Forest".into(), "1 Grizzly Bears".into()],
            ..DeckDraft::default()
        };
        let rated = RatedCards::of_draft(&draft).unwrap();
        let cosmetic = DeckDraft {
            name: "Lantern, renamed".into(),
            cards: vec!["1 Grizzly Bears *F* # my note".into(), "59 Forest".into()],
            look: Equipment {
                sleeve: Some([7; 16]),
                playmat: None,
            },
            ..draft.clone()
        };
        assert_eq!(RatedCards::of_draft(&cosmetic), Some(rated));
        for other in [
            DeckDraft {
                cards: vec!["58 Forest".into(), "2 Grizzly Bears".into()],
                ..draft.clone()
            },
            DeckDraft {
                format: "highlander".into(),
                ..draft.clone()
            },
        ] {
            assert!(RatedCards::of_draft(&other).is_some_and(|other| other != rated));
        }
        let unrated = DeckDraft {
            format: "freeform".into(),
            ..draft
        };
        assert!(RatedCards::of_draft(&unrated).is_none());
    }
}
