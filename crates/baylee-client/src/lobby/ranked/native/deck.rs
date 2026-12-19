//! Resolve the selected private Central deck exactly once before queue admission.
use super::{Account, Error, Format, LobbyState};
use baylee_account::RankedDeck;
use baylee_account::decks::DeckSnapshot;
use baylee_client_core::cardquery::PoolFacts;
use baylee_client_core::lobby::DeckSummary;
use std::sync::Arc;
use uuid::Uuid;

pub(super) struct Frozen {
    /// The desk must describe exactly the version registered with Central,
    /// even if the player edits, renames or deletes the shelf copy while waiting.
    pub(super) summary: Box<DeckSummary>,
    pub(super) version: (Uuid, u64),
    pub(super) look: baylee_account::advent::Equipment,
    pub(super) deck: RankedDeck,
    pub(super) digest: [u8; 32],
    pub(super) rating_pool: Arc<[baylee_account::ranked::PoolEntry]>,
}

pub(super) enum FreezeError {
    Account(Error),
    InvalidDeck(String),
}

impl From<Error> for FreezeError {
    fn from(error: Error) -> Self {
        Self::Account(error)
    }
}

/// Validates ranked deck shape, card rules coverage, commander identity and
/// (when catalog `PoolFacts` are available) full format legality BEFORE sending
/// a queue ticket, preventing late gateway HTTP 400 -> `Error::Rejected` failures.
pub(super) fn validate_ranked_deck(
    format: Format,
    deck: &baylee_cards::decks::LoadedDeck,
    facts: Option<&PoolFacts>,
) -> Result<(), String> {
    if let Some(facts) = facts.filter(|f| !f.is_empty()) {
        return baylee_cards::ranked::admit(format.as_str(), deck, facts);
    }
    // Even without catalog PoolFacts loaded yet, verify format shape, commander
    // rules and ranked card rules coverage locally against the compiled registry.
    let report = baylee_cards::formats::validate_loaded(
        deck,
        baylee_cards::formats::Rules {
            format: format.as_str(),
            facts: None,
            list: None,
        },
    );
    if report.standing() == baylee_cards::formats::Standing::Illegal {
        return Err(
            "deck has an invalid shape, copy count or commander identity for this ranked format"
                .into(),
        );
    }
    for card in deck
        .main
        .iter()
        .chain(&deck.sideboard)
        .chain(&deck.commanders)
    {
        let def = baylee_cards::by_index(card.index).ok_or("unknown ranked card")?;
        if !matches!(
            def.coverage,
            baylee_cards::dsl::Coverage::Implemented | baylee_cards::dsl::Coverage::Generated
        ) {
            return Err(format!(
                "{} has incomplete ranked rules coverage",
                def.faces[0].name
            ));
        }
    }
    if format == Format::Commander {
        let allowed = deck
            .commanders
            .iter()
            .filter_map(|c| baylee_cards::print_rules::identity(c.index, c.choices))
            .fold(
                baylee_core::color::ColorSet::EMPTY,
                baylee_core::color::ColorSet::union,
            );
        if deck
            .main
            .iter()
            .any(|c| !c.choices.colors().difference(allowed).is_empty())
        {
            return Err("circled colors exceed commander identity".into());
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Source {
    id: Uuid,
    revision: u64,
}

pub(super) struct Snapshot {
    name: String,
    pub(super) look: baylee_account::advent::Equipment,
    pub(super) revision: u64,
    pub(super) deck: RankedDeck,
    pub(super) registration: baylee_cards::ranked::Registration,
}

impl Source {
    pub(super) const fn at_revision(id: Uuid, revision: u64) -> Self {
        Self { id, revision }
    }

    pub(super) fn selected(state: &LobbyState, id: &str, format: Format) -> Result<Self, Error> {
        if !state
            .lobby
            .decks()
            .iter()
            .any(|d| d.id == id && d.format == format.as_str())
        {
            return Err(Error::Conflict);
        }
        let id = Uuid::parse_str(id).map_err(|_| Error::Rejected)?;
        let revision = state
            .central_handle()
            .filter(super::central::Handle::is_active)
            .ok_or(Error::Rejected)?
            .listed_deck_revision(id)?;
        Ok(Self::at_revision(id, revision))
    }

    pub(super) fn freeze(
        self,
        account: &mut Account,
        format: Format,
        facts: Option<Arc<PoolFacts>>,
    ) -> Result<Frozen, FreezeError> {
        let version = account.deck_version(self.id, self.revision)?;
        let draft = &version.draft;
        let mut summary = DeckSummary {
            id: self.id.to_string(),
            format: draft.format.clone(),
            cards: draft.cards.len(),
            sideboard: draft.sideboard.len(),
            commanders: draft.commanders.clone(),
            ..DeckSummary::default()
        };
        // Keep the selected printing and artist before projecting playable rows.
        // This runs once on the worker, never in the animation/paint path.
        let mut portrait = crate::lobby::central::decks::portraits::from_draft(draft);
        crate::lobby::offline::credit_cached_artists(
            &mut portrait.digest,
            &crate::lobby::thumbnails::cached_artists(),
        );
        portrait.apply(&mut summary);
        let snapshot = self.project(version, format)?;
        validate_ranked_deck(format, &snapshot.registration.deck, facts.as_deref())
            .map_err(FreezeError::InvalidDeck)?;
        summary.name = snapshot.name;
        Ok(Frozen {
            summary: Box::new(summary),
            version: (self.id, snapshot.revision),
            look: snapshot.look,
            deck: snapshot.deck,
            digest: snapshot.registration.digest,
            rating_pool: baylee_cards::ranked::rating_pool(&snapshot.registration)
                .into_iter()
                .map(|(card, copies)| baylee_account::ranked::PoolEntry { card, copies })
                .collect(),
        })
    }

    pub(super) const fn id(self) -> Uuid {
        self.id
    }

    pub(super) const fn version(self) -> (Uuid, u64) {
        (self.id, self.revision)
    }

    pub(super) fn read(self, account: &mut Account, format: Format) -> Result<Snapshot, Error> {
        let snapshot = account.deck_version(self.id, self.revision)?;
        self.project(snapshot, format)
    }

    fn project(self, snapshot: DeckSnapshot, format: Format) -> Result<Snapshot, Error> {
        if snapshot.id != self.id
            || snapshot.revision != self.revision
            || snapshot.draft.format != format.as_str()
        {
            return Err(Error::Conflict);
        }
        let mut draft = snapshot.draft;
        draft.cards = crate::lobby::central::decks::play_rows(&draft.cards)?;
        draft.sideboard = crate::lobby::central::decks::play_rows(&draft.sideboard)?;
        draft.commanders = crate::lobby::central::decks::play_commanders(&draft.commanders)?;
        let registration = baylee_cards::ranked::registration(
            format.as_str(),
            &draft.cards,
            &draft.sideboard,
            &draft.commanders,
        )
        .map_err(|_| Error::Rejected)?;
        let [cards, sideboard, commanders] =
            baylee_cards::ranked::playable_rows(&registration.deck).map_err(|_| Error::Rejected)?;
        Ok(Snapshot {
            name: draft.name,
            look: draft.look,
            revision: snapshot.revision,
            deck: RankedDeck {
                format,
                cards,
                sideboard,
                commanders,
            },
            registration,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::{advent::Equipment, decks::DeckDraft};

    #[test]
    fn registered_rows_and_ranked_elo_stay_identical_when_only_private_equipment_changes() {
        let id = Uuid::now_v7();
        let source = Source::at_revision(id, 3);
        let project = |look| {
            let draft = DeckDraft {
                format: "standard".into(),
                cards: vec!["1 Cryptic Spires *H* circles=WU # private plan".into()],
                look,
                ..DeckDraft::default()
            };
            source
                .project(
                    DeckSnapshot {
                        id,
                        revision: 3,
                        draft,
                    },
                    Format::Standard,
                )
                .unwrap()
        };
        let design = Equipment {
            sleeve: Some(*Uuid::now_v7().as_bytes()),
            playmat: None,
        };
        let a = project(Equipment::default());
        let b = project(design);
        assert_eq!(b.look, design);
        assert_ne!(a.look, b.look);
        assert_eq!(a.deck.cards, b.deck.cards);
        let row = baylee_core::deckrow::parse(&a.deck.cards[0]).unwrap();
        assert_eq!(row.name, "Cryptic Spires");
        assert_eq!(
            row.print.finish,
            Some(baylee_core::preset::Finish::Holographic)
        );
        assert!(row.note.is_none());
        assert!(row.print.scryfall_id.is_some());
        assert_eq!(a.registration.digest, b.registration.digest);
        assert_eq!(
            baylee_cards::ranked::rating_pool(&a.registration),
            baylee_cards::ranked::rating_pool(&b.registration)
        );
    }

    #[test]
    fn pre_queue_validation_rejects_short_standard_decks_and_accepts_legal_ones() {
        let short = baylee_cards::ranked::registration("standard", &["59 Forest".into()], &[], &[])
            .unwrap();
        assert!(validate_ranked_deck(Format::Standard, &short.deck, None).is_err());
        let valid = baylee_cards::ranked::registration("standard", &["60 Forest".into()], &[], &[])
            .unwrap();
        assert!(validate_ranked_deck(Format::Standard, &valid.deck, None).is_ok());
    }

    #[test]
    fn blank_lines_in_saved_deck_rows_do_not_trigger_ranked_rejection() {
        let id = Uuid::now_v7();
        let source = Source::at_revision(id, 1);
        let draft = DeckDraft {
            format: "standard".into(),
            cards: vec![String::new(), "  ".into(), "60 Forest".into()],
            ..DeckDraft::default()
        };
        let snap = source
            .project(
                DeckSnapshot {
                    id,
                    revision: 1,
                    draft,
                },
                Format::Standard,
            )
            .unwrap();
        assert_eq!(snap.deck.cards.len(), 1);
    }
}
