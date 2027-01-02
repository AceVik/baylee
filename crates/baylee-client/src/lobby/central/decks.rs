//! Private deck operations use the serial Central account worker. Only the
//! public starter catalogue belongs to the selected gateway.
use super::Handle;
use crate::lobby::{LobbyEvent, LobbyRequest, LobbyState, Mailbox, Reply};
use baylee_account::{
    Error,
    clerk::Clerk,
    decks::{DeckDraft, DeckSummary},
};
use baylee_client_core::{
    Phrase,
    deckbuilder::saves::DeckSave,
    i18n::Lang,
    lobby::{
        DeckSummary as Row,
        library::{self, Request as LibraryRequest},
    },
};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};
use uuid::Uuid;

pub(in crate::lobby) mod create;
mod history;
mod play;
pub(in crate::lobby) mod portraits;
pub(in crate::lobby) mod rated;
pub(crate) use play::{play_commanders, play_rows};
pub(in crate::lobby) use portraits::summaries;
mod shared;
pub(in crate::lobby) mod wanted;
use rated::RatedCards;

/// The library's current revisions. Pickers and the shelf read them in every
/// painted frame, while the worker keeps [`Versions`] locked across a whole
/// network call. They therefore have a lock of their own, and nobody holds it
/// for longer than one read or write of the maps.
#[derive(Clone, Default)]
pub(super) struct Listed(Arc<Mutex<Heads>>);

#[derive(Default)]
struct Heads {
    /// Whether Central has sent its list, which may be an empty one.
    came: bool,
    revisions: BTreeMap<Uuid, u64>,
    /// The rated cards of revisions this session has read or written. A
    /// saved revision never changes, so an entry cannot go stale.
    cards: BTreeMap<(Uuid, u64), RatedCards>,
}

/// Revisions per deck whose cards stay known: the head and a few behind it,
/// for a room or a match still bound to one of them.
const KNOWN_REVISIONS: usize = 8;

impl Listed {
    fn heads(&self) -> MutexGuard<'_, Heads> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn get(&self, id: Uuid) -> Option<u64> {
        self.heads().revisions.get(&id).copied()
    }

    fn insert(&self, id: Uuid, revision: u64) {
        self.heads().revisions.insert(id, revision);
    }

    fn remove(&self, id: Uuid) {
        let mut heads = self.heads();
        heads.revisions.remove(&id);
        heads.cards.retain(|(deck, _), _| *deck != id);
    }

    /// A fresh list from Central: what it no longer names is gone.
    fn replace(&self, revisions: BTreeMap<Uuid, u64>) {
        let mut heads = self.heads();
        heads.cards.retain(|(id, _), _| revisions.contains_key(id));
        heads.revisions = revisions;
        heads.came = true;
    }

    fn learn(&self, id: Uuid, revision: u64, cards: Option<RatedCards>) {
        let Some(cards) = cards else { return };
        let mut heads = self.heads();
        heads.cards.insert((id, revision), cards);
        let known: Vec<_> = heads
            .cards
            .range((id, 0)..=(id, u64::MAX))
            .map(|(&at, _)| at)
            .collect();
        for old in &known[..known.len().saturating_sub(KNOWN_REVISIONS)] {
            heads.cards.remove(old);
        }
    }

    fn cards(&self, id: Uuid, revision: u64) -> Option<RatedCards> {
        self.heads().cards.get(&(id, revision)).copied()
    }
}

#[derive(Default)]
pub(super) struct Versions {
    listed: Listed,
    /// Loaded or just committed in the editor. A background list cannot
    /// advance the base of a draft that was opened on another revision.
    edited: BTreeMap<Uuid, u64>,
    history: Option<(Uuid, u64)>,
}

impl Versions {
    pub(super) fn new(listed: Listed) -> Self {
        Self {
            listed,
            ..Self::default()
        }
    }
}

pub(super) fn new_epoch() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1 << 63);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Handle {
    /// Advance only a revision this worker had actually seen. A newer edit on
    /// another device must still conflict with a stale open builder.
    pub(in crate::lobby) fn appearance_saved(&self, id: Uuid, previous: u64, saved: u64) {
        if let Ok(mut versions) = self.library.lock()
            && versions.edited.get(&id) == Some(&previous)
        {
            versions.edited.insert(id, saved);
        }
        self.listed
            .learn(id, saved, self.listed.cards(id, previous));
        self.listed
            .heads()
            .revisions
            .entry(id)
            .and_modify(|r| *r = (*r).max(saved))
            .or_insert(saved);
    }

    #[cfg(any(test, feature = "dev-control"))]
    pub(in crate::lobby) fn set_listed_revision_for_test(&self, id: Uuid, revision: u64) {
        self.listed.insert(id, revision);
    }

    /// The lock a library request holds for as long as it runs.
    #[cfg(test)]
    pub(in crate::lobby) fn busy_library_for_test(&self) -> impl Sized + '_ {
        self.library.lock().unwrap()
    }

    /// The revision the library lists, also while the worker is on the network.
    pub(crate) fn listed_deck_revision(&self, id: Uuid) -> Result<u64, Error> {
        self.listed.get(id).ok_or(Error::Conflict)
    }

    /// Whether `decks` are the whole library as Central listed it, and not one
    /// that is still on its way.
    pub(in crate::lobby) fn lists(&self, decks: &[Row]) -> bool {
        let heads = self.listed.heads();
        let listed = |deck: &Row| id(&deck.id).is_ok_and(|id| heads.revisions.contains_key(&id));
        heads.came && heads.revisions.len() == decks.len() && decks.iter().all(listed)
    }

    /// The rated cards of a revision this session has seen.
    pub(in crate::lobby) fn deck_cards(&self, id: Uuid, revision: u64) -> Option<RatedCards> {
        self.listed.cards(id, revision)
    }

    /// A worker job read or wrote this revision and knows what it holds.
    pub(in crate::lobby) fn learn_deck_cards(&self, id: Uuid, revision: u64, cards: RatedCards) {
        self.listed.learn(id, revision, Some(cards));
    }

    /// Whether the library no longer holds the cards of `revision`: the deck
    /// is gone, or a later save is not known to have kept every card. The
    /// render thread never waits behind an account-worker network operation.
    pub(crate) fn deck_cards_changed(&self, id: Uuid, revision: u64) -> bool {
        let heads = self.listed.heads();
        heads.revisions.get(&id).is_none_or(|&latest| {
            latest > revision
                && heads
                    .cards
                    .get(&(id, revision))
                    .is_none_or(|cards| heads.cards.get(&(id, latest)) != Some(cards))
        })
    }

    pub(crate) fn draft_store(&self) -> Option<crate::buildui::draft::private::Private> {
        self.draft_store.clone()
    }
    pub(crate) fn library_epoch(&self) -> u64 {
        self.library_epoch
    }

    /// `AppExit` is the one blocking deck operation. A deletion whose undo
    /// expired during shutdown still targets the authenticated library.
    #[cfg(not(target_arch = "wasm32"))]
    pub(in crate::lobby) fn flush_deck_delete(&self, key: &str) -> Result<(), Error> {
        let id = id(key)?;
        let versions = self.library.clone();
        self.call(async move |account| {
            let expected = versions
                .lock()
                .map_err(|_| Error::Unavailable)?
                .expected(id)?;
            account.delete_deck(id, expected).await
        })
    }
}

fn id(value: &str) -> Result<Uuid, Error> {
    let id = Uuid::parse_str(value).map_err(|_| Error::Rejected)?;
    if id.get_version_num() != 7 || id.get_variant() != uuid::Variant::RFC4122 {
        return Err(Error::Rejected);
    }
    Ok(id)
}

fn failure(lang: Lang, error: Error) -> String {
    if error == Error::Conflict {
        Phrase::PrivateDeckChanged.text(lang).into()
    } else {
        Phrase::LibraryReadFailed.text(lang).into()
    }
}

/// Maximum deck name length accepted by `DeckDraft::validate`.
const MAX_DECK_NAME_BYTES: usize = 64;

fn fit_name(text: &str, max_bytes: usize) -> &str {
    let mut end = text.len().min(max_bytes);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].trim_end()
}

/// A distinct name for a duplicated personal deck, matching the offline
/// library (`Phrase::ListCopyName`) and staying within Central's 64-byte cap.
fn copy_name(original: &str, existing: &[String], lang: Lang) -> String {
    let raw = Phrase::ListCopyName.fill(lang, &[original]);
    let base = fit_name(&raw, MAX_DECK_NAME_BYTES).to_string();
    if !existing.iter().any(|n| n.eq_ignore_ascii_case(&base)) {
        return base;
    }
    for n in 2usize.. {
        let suffix = format!(" ({n})");
        let prefix = fit_name(&base, MAX_DECK_NAME_BYTES.saturating_sub(suffix.len()));
        let candidate = format!("{prefix}{suffix}");
        if !existing
            .iter()
            .any(|name| name.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
    }
    base
}

enum CopySource {
    Own {
        id: Uuid,
        existing: Vec<String>,
        lang: Lang,
    },
    Published(shared::Source),
}

fn copy_source(state: &mut LobbyState, key: &str) -> Result<CopySource, Error> {
    if state.lobby.decks().iter().any(|deck| deck.id == key) {
        let existing = state
            .lobby
            .decks()
            .iter()
            .map(|deck| deck.name.clone())
            .collect();
        return Ok(CopySource::Own {
            id: id(key)?,
            existing,
            lang: state.lobby.lang(),
        });
    }
    Ok(CopySource::Published(shared::published(state, key)?))
}

#[derive(Clone, Copy)]
enum Target {
    Event,
    Library,
    Autosave,
}

impl Target {
    fn refused(self, lang: Lang, error: Error) -> Reply {
        let why = failure(lang, error);
        match self {
            Self::Event => Reply::Event(LobbyEvent::Failed(why)),
            Self::Library => Reply::Event(LobbyEvent::Library(library::Reply::Failed(why))),
            Self::Autosave => Reply::AutoSaveFailed { why: Some(why) },
        }
    }
}

// Only jobs lock the versions, and they run one at a time, each to its end.
#[allow(clippy::await_holding_lock)]
fn submit(
    state: &LobbyState,
    mailbox: &Mailbox,
    target: Target,
    work: impl AsyncFnOnce(&mut Clerk, &mut Versions) -> Result<Reply, Error> + Send + 'static,
) {
    let Some(handle) = state.central_handle() else {
        return;
    };
    let session = handle.clone();
    let versions = handle.library.clone();
    let lang = state.lobby.lang();
    let writer = mailbox.0.clone();
    let accepted = handle.submit(async move |account| {
        let reply = match versions.lock() {
            Ok(mut versions) => work(account, &mut versions).await,
            Err(_) => Err(Error::Unavailable),
        }
        .unwrap_or_else(|error| target.refused(lang, error));
        if let Ok(mut replies) = writer.lock() {
            replies.push(Reply::LibrarySession(session, Box::new(reply)));
        }
    });
    if !accepted && let Ok(mut replies) = mailbox.0.lock() {
        replies.push(Reply::LibrarySession(
            handle,
            Box::new(target.refused(lang, Error::Busy)),
        ));
    }
}

#[allow(clippy::too_many_lines)]
pub(in crate::lobby) fn dispatch(
    state: &mut LobbyState,
    mailbox: &Mailbox,
    request: LobbyRequest,
) -> Option<LobbyRequest> {
    if !state.has_central_account() {
        return Some(request);
    }
    match request {
        LobbyRequest::ListDecks => {
            submit(state, mailbox, Target::Event, async |account, versions| {
                let decks = account.list_decks().await?;
                let heads: BTreeMap<_, _> = decks.iter().map(|d| (d.id, d.revision)).collect();
                versions.edited.retain(|id, _| heads.contains_key(id));
                versions.listed.replace(heads);
                Ok(Reply::Event(LobbyEvent::Decks(
                    summaries(account, decks).await,
                )))
            });
        }
        LobbyRequest::LoadDeck { deck_id } => {
            submit(
                state,
                mailbox,
                Target::Event,
                async move |account, versions| {
                    let id = id(&deck_id)?;
                    let deck = account.load_deck(id).await?;
                    versions.edited.insert(id, deck.revision);
                    let d = deck.draft;
                    versions
                        .listed
                        .learn(id, deck.revision, RatedCards::of_draft(&d));
                    Ok(Reply::Event(LobbyEvent::DeckLoaded {
                        id: deck_id,
                        name: d.name,
                        format: d.format,
                        cards: d.cards,
                        sideboard: d.sideboard,
                        commanders: d.commanders,
                    }))
                },
            );
        }
        LobbyRequest::SaveDeck {
            deck_id,
            name,
            cards,
            sideboard,
            commanders,
            format,
        } => {
            let draft = Updated {
                name,
                cards,
                sideboard,
                commanders,
                format,
            };
            submit(
                state,
                mailbox,
                Target::Event,
                async move |account, versions| {
                    let saved = versions
                        .save(account, deck_id.as_deref(), draft, true)
                        .await?;
                    Ok(Reply::Event(LobbyEvent::DeckSaved {
                        deck_id: deck_id.is_none().then(|| saved.id.to_string()),
                    }))
                },
            );
        }
        LobbyRequest::DeleteDeck { deck_id } => {
            submit(
                state,
                mailbox,
                Target::Event,
                async move |account, versions| {
                    let id = id(&deck_id)?;
                    account.delete_deck(id, versions.expected(id)?).await?;
                    versions.edited.remove(&id);
                    versions.listed.remove(id);
                    Ok(Reply::Event(LobbyEvent::DeckDeleted))
                },
            );
        }
        LobbyRequest::Library(LibraryRequest::Copy(key)) => {
            let source = copy_source(state, &key);
            submit(
                state,
                mailbox,
                Target::Library,
                async move |account, versions| {
                    let (saved, portrait, cards) = match source? {
                        CopySource::Own { id, existing, lang } => {
                            let snapshot = account.load_deck(id).await?;
                            let name = copy_name(&snapshot.draft.name, &existing, lang);
                            let portrait = portraits::from_draft(&snapshot.draft);
                            let cards = RatedCards::of_draft(&snapshot.draft);
                            (account.copy_deck(snapshot, name).await?, portrait, cards)
                        }
                        CopySource::Published(published) => {
                            let draft = published.read().await?;
                            let portrait = portraits::from_draft(&draft);
                            let cards = RatedCards::of_draft(&draft);
                            (account.save_deck(None, None, draft).await?, portrait, cards)
                        }
                    };
                    portraits::remember(account, saved.id, saved.revision, portrait).await;
                    versions.listed.insert(saved.id, saved.revision);
                    versions.listed.learn(saved.id, saved.revision, cards);
                    Ok(Reply::Event(LobbyEvent::Library(library::Reply::Copied(
                        saved.id.to_string(),
                    ))))
                },
            );
        }
        LobbyRequest::Library(request) => {
            let shared = match &request {
                LibraryRequest::House => true,
                LibraryRequest::History(key) | LibraryRequest::Version(key, _) => {
                    state
                        .lobby
                        .library()
                        .house
                        .iter()
                        .any(|house| house.id == *key)
                        && !state.lobby.decks().iter().any(|deck| deck.id == *key)
                }
                _ => false,
            };
            if shared {
                return Some(LobbyRequest::Library(request));
            }
            submit(
                state,
                mailbox,
                Target::Library,
                async move |account, versions| {
                    Ok(Reply::Event(LobbyEvent::Library(
                        history::apply(account, versions, request).await?,
                    )))
                },
            );
        }
        other => return Some(other),
    }
    None
}

pub(in crate::lobby) fn summary(value: DeckSummary) -> baylee_client_core::lobby::DeckSummary {
    let mut colors = baylee_core::color::ColorSet::EMPTY;
    let mut led_by = Vec::new();
    let leaders: Vec<baylee_core::deckdigest::Leader> = value
        .commanders
        .iter()
        .filter_map(|name| {
            let index = baylee_cards::decks::known_by_name(name)?;
            let def = baylee_cards::known(index)?;
            colors = colors.union(def.color_identity);
            led_by.push(index);
            Some(baylee_core::deckdigest::Leader {
                name: name.clone(),
                scryfall_id: def.scryfall_id.to_owned(),
                lang: "en".to_owned(),
                finish: baylee_core::preset::Finish::Normal,
                has_back_image: def.faces.len() > 1,
                artist: String::new(),
            })
        })
        .collect();
    let identity: String = baylee_core::color::Color::ALL
        .into_iter()
        .filter(|c| colors.contains(*c))
        .map(baylee_core::color::Color::symbol)
        .collect();
    let format = baylee_cards::formats::canonical_format(&value.format).to_owned();
    // Surface obvious deck-shape violations on Central deck summaries immediately
    // so Ranked / DeckPicker badges reflect them before queuing.
    let legality = shape_legality_hint(
        &format,
        value.copies,
        value.side_copies,
        value.commanders.len(),
        &led_by,
    );
    baylee_client_core::lobby::DeckSummary {
        id: value.id.to_string(),
        name: value.name,
        format,
        cards: value.cards,
        sideboard: value.sideboard,
        copies: value.copies,
        side_copies: value.side_copies,
        identity,
        commanders: value.commanders,
        leaders,
        legality,
        updated_at: u64::try_from(value.updated_at).unwrap_or_default(),
        ..Default::default()
    }
}

fn shape_legality_hint(
    format: &str,
    copies: u32,
    side_copies: u32,
    commanders: usize,
    led_by: &[baylee_core::ids::CardIndex],
) -> baylee_client_core::lobby::DeckLegality {
    use baylee_cards::formats::{Shape, limits_led_by, shape_of};

    // Central only lists counts. A passing shape cannot confirm singleton
    // or catalog legality, so defer that verdict to the full check.
    let bad = limits_led_by(format, led_by).is_some_and(|limits| {
        let main = copies as usize;
        if side_copies as usize > limits.side {
            return true;
        }
        if shape_of(format) == Some(Shape::Commander) {
            // A stored leader may already be included in the main rows.
            return !(1..=2).contains(&commanders)
                || (limits.exact && main > limits.main)
                || main.saturating_add(commanders) < limits.main;
        }
        commanders > 0 || main < limits.main || (limits.exact && main != limits.main)
    });
    if bad {
        baylee_client_core::lobby::DeckLegality {
            standing: "illegal".into(),
            problems: Vec::new(),
        }
    } else {
        baylee_client_core::lobby::DeckLegality::default()
    }
}

struct Updated {
    name: String,
    cards: Vec<String>,
    sideboard: Vec<String>,
    commanders: Vec<String>,
    format: Option<String>,
}

impl Versions {
    fn expected(&self, id: Uuid) -> Result<u64, Error> {
        self.edited
            .get(&id)
            .copied()
            .or_else(|| self.listed.get(id))
            .ok_or(Error::Conflict)
    }

    async fn save(
        &mut self,
        account: &mut Clerk,
        identity: Option<&str>,
        edits: Updated,
        archive: bool,
    ) -> Result<DeckSummary, Error> {
        let deck = identity.map(id).transpose()?;
        let (expected, mut draft) = if let Some(id) = deck {
            let expected = self.expected(id)?;
            let source = account.load_deck(id).await?;
            if source.revision != expected {
                return Err(Error::Conflict);
            }
            (Some(expected), source.draft)
        } else {
            (None, DeckDraft::default())
        };
        draft.name = edits.name;
        draft.cards = edits.cards;
        draft.sideboard = edits.sideboard;
        draft.commanders = edits.commanders;
        if let Some(format) = edits.format {
            draft.format = format;
        } else if draft.format.is_empty() {
            draft.format = if draft.commanders.is_empty() {
                "freeform"
            } else {
                "commander"
            }
            .into();
        }
        let portrait = portraits::from_draft(&draft);
        let cards = RatedCards::of_draft(&draft);
        let saved = account
            .save_deck_visit(deck, expected, draft, archive)
            .await?;
        portraits::remember(account, saved.id, saved.revision, portrait).await;
        self.edited.insert(saved.id, saved.revision);
        self.listed.insert(saved.id, saved.revision);
        self.listed.learn(saved.id, saved.revision, cards);
        Ok(saved)
    }
}

pub(in crate::lobby) fn autosave(state: &mut LobbyState, mailbox: &Mailbox, save: &DeckSave) {
    if save.draft.editing.is_none() {
        create::start(state, mailbox, save);
        return;
    }
    let save = save.clone();
    submit(
        state,
        mailbox,
        Target::Autosave,
        async move |account, versions| {
            let existing = save.draft.editing;
            let edits = Updated {
                name: save.draft.name.trim().into(),
                format: Some(save.format),
                cards: save.draft.main,
                sideboard: save.draft.side,
                commanders: save.draft.commanders,
            };
            let saved = versions
                .save(account, existing.as_deref(), edits, save.versioned)
                .await?;
            Ok(Reply::AutoSaved {
                deck_id: existing.is_none().then(|| saved.id.to_string()),
                archived: existing.is_some() && save.versioned,
            })
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_uses_the_sideboard_limit_of_each_format() {
        let illegal =
            |key, main, side, leaders| shape_legality_hint(key, main, side, leaders, &[]).illegal();
        for name in ["highlander", "euhighlander"] {
            assert!(!illegal(name, 100, 0, 0));
            assert!(!illegal(name, 101, 0, 0));
            assert!(illegal(name, 99, 0, 0));
            assert!(illegal(name, 100, 1, 0));
        }
        assert!(!illegal("gladiator", 100, 15, 0));
        assert!(illegal("gladiator", 101, 0, 0));
        assert!(illegal("commander", 100, 1, 1));
        assert!(illegal("standard", 60, 0, 1));
    }

    #[test]
    fn a_list_refresh_does_not_advance_a_private_editors_revision() {
        let id = Uuid::now_v7();
        let mut versions = Versions::default();
        assert_eq!(versions.expected(id), Err(Error::Conflict));
        versions.listed.insert(id, 1);
        assert_eq!(versions.expected(id), Ok(1));
        versions.edited.insert(id, 1);
        versions.listed.insert(id, 2);
        assert_eq!(versions.expected(id), Ok(1));
        assert!(super::id("system:starter").is_err());
        assert_eq!(super::id(&id.to_string()), Ok(id));
    }

    #[test]
    fn duplicating_an_own_central_deck_plans_an_account_copy_and_names_it() {
        let own = Uuid::now_v7();
        let mut state = LobbyState::default();
        state.lobby.apply(LobbyEvent::Decks(vec![
            baylee_client_core::lobby::DeckSummary {
                id: own.to_string(),
                name: "Burn".to_string(),
                ..Default::default()
            },
        ]));
        assert!(matches!(
            copy_source(&mut state, &own.to_string()),
            Ok(CopySource::Own { id, .. }) if id == own
        ));
        assert!(matches!(
            copy_source(&mut state, &Uuid::now_v7().to_string()),
            Err(Error::Conflict)
        ));

        let en_base = Phrase::ListCopyName.fill(Lang::En, &["Burn"]);
        assert_eq!(copy_name("Burn", &["Burn".to_string()], Lang::En), en_base);
        assert_eq!(
            copy_name("Burn", &["Burn".to_string(), en_base.clone()], Lang::En),
            format!("{en_base} (2)")
        );
        assert_eq!(
            copy_name("Burn", &[], Lang::De),
            Phrase::ListCopyName.fill(Lang::De, &["Burn"])
        );
        let long = "Ä".repeat(40);
        let fitted = copy_name(&long, &[], Lang::De);
        assert!(!fitted.is_empty() && fitted.len() <= MAX_DECK_NAME_BYTES);
    }
}
