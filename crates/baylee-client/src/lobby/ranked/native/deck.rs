//! Resolve the selected private Central deck exactly once before queue admission.
use super::{Account, Error, Format, LobbyState};
use baylee_account::RankedDeck;
use baylee_account::decks::DeckSnapshot;
use baylee_cardtext::RankedCheck;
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
    InvalidDeck(Rejection),
}

impl From<Error> for FreezeError {
    fn from(error: Error) -> Self {
        Self::Account(error)
    }
}

/// Keep the reason typed until draw, so changing language also updates a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::lobby::ranked) enum Rejection {
    /// What is wrong with the deck in its format.
    Format(Format, Vec<baylee_cardtext::Problem>),
    /// Cards the official gateway has no verdict on.
    MissingVerdicts(usize),
    /// A card whose rules are not all there.
    Incomplete(u32),
    /// The gateway's own words, for a reason this build has none for.
    Said(String),
    /// The match's host did not take the decks after all: the match is given
    /// back. The reason, where one could be had.
    AtHost(Option<Box<Self>>),
}

impl Rejection {
    /// What it means for the player, above [`Self::message`].
    pub(in crate::lobby::ranked) const fn headline(&self) -> baylee_client_core::Phrase {
        match self {
            Self::AtHost(_) => baylee_client_core::Phrase::RankedHostRefused,
            _ => baylee_client_core::Phrase::RankedInvalidDeck,
        }
    }

    pub(in crate::lobby::ranked) fn message(&self, lang: baylee_client_core::i18n::Lang) -> String {
        use baylee_client_core::{deckcheck, i18n::Phrase};
        match self {
            Self::Said(reason) => reason.clone(),
            Self::AtHost(why) => why
                .as_ref()
                .map_or_else(String::new, |why| why.message(lang)),
            Self::MissingVerdicts(count) => Phrase::CheckCardsUnknown.fill_count(lang, *count, &[]),
            Self::Incomplete(card) => {
                Phrase::RankedIncompleteCard.fill(lang, &[&deckcheck::english_name(*card)])
            }
            Self::Format(format, problems) => {
                let context = deckcheck::Context {
                    format: format.as_str(),
                    list: "",
                    lang,
                };
                problems
                    .iter()
                    .map(|&problem| deckcheck::problem(problem, context, &deckcheck::english_name))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
    }
}

/// Whether `deck` may be queued, by the best word there is on it.
///
/// The duel is played on the host Central picks, which checks both decks with
/// its own card table. So a home gateway without a table, or with an old one,
/// decides nothing here. What is wrong by itself is refused at once; `ask` is
/// the official gateway's answer, given before anybody is matched; and only
/// where it gives none does the home table count, for what it knows to be
/// broken. A deck nobody could check is queued: a host that does not take it
/// says so before a game exists, and nothing is rated ([`Rejection::AtHost`]).
pub(super) fn admitted(
    format: Format,
    deck: &baylee_cards::decks::LoadedDeck,
    home: Option<&PoolFacts>,
    ask: impl FnOnce() -> Option<RankedCheck>,
) -> Result<(), Rejection> {
    use baylee_cardtext::Problem;
    let problems = |facts: Option<&PoolFacts>| {
        let rules = baylee_cards::formats::Rules {
            format: format.as_str(),
            facts,
            list: None,
        };
        baylee_cards::formats::validate_loaded(deck, rules).problems
    };
    let refuse = |problems: Vec<Problem>| {
        if problems.is_empty() {
            Ok(())
        } else {
            Err(Rejection::Format(format, problems))
        }
    };
    // Without a table the check still knows the bans this build was made
    // with, and the host's list may be a newer one.
    let mut shape = problems(None);
    shape.retain(|problem| {
        !matches!(
            problem,
            Problem::Banned { .. } | Problem::Restricted { .. } | Problem::NotLegal { .. }
        )
    });
    refuse(shape)?;
    if let Some(card) = baylee_cards::ranked::incomplete(deck) {
        return Err(Rejection::Incomplete(card.get()));
    }
    if let Some(said) = ask() {
        return told(format, said).map_or(Ok(()), Err);
    }
    refuse(problems(home.filter(|facts| !facts.is_empty())))
}

/// A gateway's answer as a refusal; `None` where it takes the deck.
fn told(format: Format, said: RankedCheck) -> Option<Rejection> {
    if said.legal {
        return None;
    }
    Some(if !said.problems.is_empty() {
        Rejection::Format(format, said.problems)
    } else if !said.unknown.is_empty() {
        Rejection::MissingVerdicts(said.unknown.len())
    } else if let Some(card) = said.incomplete {
        Rejection::Incomplete(card)
    } else {
        Rejection::Said(said.reason.unwrap_or_default())
    })
}

/// The official gateway's word on `deck`; `None` where it has none to give.
fn official(account: &Account, deck: &RankedDeck) -> Option<RankedCheck> {
    let origin = account.official_gateway()?;
    let said = account
        .check_ranked_deck::<serde_json::Value>(&origin, deck)
        .inspect_err(|error| bevy::log::debug!(?error, "nobody checked the ranked deck"))
        .ok()?;
    read(said)
}

/// A later gateway may name a problem this build does not know: that one is
/// left out, and its sentence stands for it.
fn read(mut said: serde_json::Value) -> Option<RankedCheck> {
    if let Some(problems) = said.get_mut("problems").and_then(|p| p.as_array_mut()) {
        problems.retain(|problem| {
            serde_json::from_value::<baylee_cardtext::Problem>(problem.clone()).is_ok()
        });
    }
    serde_json::from_value(said).ok()
}

/// Why the host of a match may have refused `deck`: the official gateway is
/// asked once more, because Central hands on that a host refused and not why.
pub(super) fn after_the_host(account: &Account, deck: &RankedDeck) -> Rejection {
    Rejection::AtHost(
        official(account, deck).and_then(|said| told(deck.format, said).map(Box::new)),
    )
}

/// What the player's own gateway says about cards, and which gateway it is.
#[derive(Default)]
pub(super) struct Home {
    pub(super) origin: String,
    pub(super) facts: Option<Arc<PoolFacts>>,
}

impl Home {
    /// Whether its table is the official gateway's own: asking again would
    /// say the same.
    fn answers_for(&self, official: Option<&str>) -> bool {
        self.facts.as_ref().is_some_and(|facts| !facts.is_empty())
            && official.is_some_and(|origin| origin == self.origin.trim_end_matches('/'))
    }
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
            .any(|d| d.id == id && d.format == format.as_str() && super::super::queue::candidate(d))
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
        home: &Home,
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
        admitted(
            format,
            &snapshot.registration.deck,
            home.facts.as_deref(),
            || {
                if home.answers_for(account.official_gateway().as_deref()) {
                    return None;
                }
                official(account, &snapshot.deck)
            },
        )
        .map_err(FreezeError::InvalidDeck)?;
        summary.name = snapshot.name;
        Ok(Frozen {
            summary: Box::new(summary),
            version: (self.id, snapshot.revision),
            look: snapshot.look,
            deck: snapshot.deck,
            digest: snapshot.registration.digest,
            rating_pool: crate::lobby::central::decks::rated::rating_pool(&snapshot.registration),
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
            || baylee_cards::formats::canonical_format(&snapshot.draft.format) != format.as_str()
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

    fn catalog(key: &str, verdict: &str) -> PoolFacts {
        let line = |name, status: &str| baylee_cardtext::CardLine {
            index: baylee_cards::decks::by_name(name).unwrap().get(),
            legalities: [(key.to_owned(), status.to_owned())].into(),
            printed: Vec::new(),
        };
        let lines = if key == "commander" {
            vec![line("Forest", "legal"), line("General Tazri", verdict)]
        } else {
            vec![line("Forest", verdict)]
        };
        baylee_cardtext::PoolFactsBody::assemble(Vec::new(), lines).into()
    }

    fn registered(format: Format, cards: &str, side: &[&str], leaders: &[&str]) -> RankedDeckOf {
        let own = |rows: &[&str]| rows.iter().map(ToString::to_string).collect::<Vec<_>>();
        baylee_cards::ranked::registration(
            format.as_str(),
            &[cards.into()],
            &own(side),
            &own(leaders),
        )
        .unwrap()
        .deck
    }
    type RankedDeckOf = baylee_cards::decks::LoadedDeck;

    const LEGAL: [(Format, &str, &str, &[&str]); 3] = [
        (Format::Standard, "standard", "60 Forest", &[]),
        (Format::Highlander, "vintage", "100 Forest", &[]),
        (
            Format::Commander,
            "commander",
            "99 Forest",
            &["General Tazri"],
        ),
    ];

    /// The fault of 27.12.2026: a gateway whose operator never filled the
    /// card table, and nobody to ask on top of it.
    #[test]
    fn a_home_gateway_without_a_card_table_keeps_no_legal_deck_from_the_queue() {
        for (format, key, cards, leaders) in LEGAL {
            let deck = registered(format, cards, &[], leaders);
            let check = |home: Option<&PoolFacts>| admitted(format, &deck, home, || None);
            assert_eq!(check(None), Ok(()));
            assert_eq!(check(Some(&PoolFacts::default())), Ok(()));
            // A table that says nothing about the format, and one that does.
            assert_eq!(check(Some(&catalog("legacy", "legal"))), Ok(()));
            assert_eq!(check(Some(&catalog(key, "legal"))), Ok(()));
        }
    }

    #[test]
    fn a_deck_known_to_be_broken_is_still_refused_before_the_queue() {
        for (format, key, cards, leaders) in LEGAL {
            let deck = registered(format, cards, &[], leaders);
            let rejected =
                admitted(format, &deck, Some(&catalog(key, "banned")), || None).unwrap_err();
            assert!(matches!(rejected, Rejection::Format(_, _)));
            let said = rejected.message(baylee_client_core::i18n::Lang::De);
            let card = leaders.first().unwrap_or(&"Forest");
            assert!(said.contains(card), "{said}");
        }
        // Too small: no table is needed to know it, and nobody is asked.
        let short = registered(Format::Standard, "59 Forest", &[], &[]);
        assert!(matches!(
            admitted(Format::Standard, &short, None, || panic!("asked")),
            Err(Rejection::Format(_, _))
        ));
    }

    #[test]
    fn the_official_gateways_word_counts_more_than_the_home_table() {
        let deck = registered(Format::Standard, "60 Forest", &[], &[]);
        let forest = baylee_cards::decks::by_name("Forest").unwrap().get();
        let check = |home: &str, said: RankedCheck| {
            let home = catalog("standard", home);
            admitted(Format::Standard, &deck, Some(&home), || Some(said))
        };
        let taken = RankedCheck {
            legal: true,
            ..RankedCheck::default()
        };
        // A home table nobody refreshed since the card was allowed.
        assert_eq!(check("banned", taken), Ok(()));
        let banned = RankedCheck {
            problems: vec![baylee_cardtext::Problem::Banned { card: forest }],
            reason: Some("Forest is banned in Standard".into()),
            ..RankedCheck::default()
        };
        let refused = check("legal", banned).unwrap_err();
        let said = refused.message(baylee_client_core::i18n::Lang::De);
        assert!(said.contains("Forest"), "{said}");
        let unknown = RankedCheck {
            unknown: vec![forest],
            ..RankedCheck::default()
        };
        assert_eq!(check("legal", unknown), Err(Rejection::MissingVerdicts(1)));
        // A gateway newer than this client, with a reason it has no words for.
        let later = read(serde_json::json!({
            "legal": false,
            "problems": [{"kind": "too_shiny", "card": 1}],
            "reason": "Forest is too shiny",
            "since": "2027-01-01",
        }))
        .unwrap();
        assert_eq!(
            check("legal", later),
            Err(Rejection::Said("Forest is too shiny".into()))
        );
    }

    #[test]
    fn the_official_gateway_is_not_asked_about_its_own_table() {
        let home = |origin: &str, facts: PoolFacts| Home {
            origin: origin.into(),
            facts: Some(Arc::new(facts)),
        };
        let official = Some("https://official.example");
        let full = || catalog("standard", "legal");
        assert!(home("https://official.example/", full()).answers_for(official));
        assert!(!home("https://official.example", PoolFacts::default()).answers_for(official));
        assert!(!home("https://friend.example", full()).answers_for(official));
        assert!(!home("http://127.0.0.1:1", full()).answers_for(None));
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
