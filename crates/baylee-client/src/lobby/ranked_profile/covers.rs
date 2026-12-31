//! Coalesce shelf changes on the account worker. The frame only compares
//! public choices and revision numbers, never cards.
use super::{Book, Inbox, LobbyState, delivered};
use crate::lobby::central::decks::{play_commanders, play_rows, portraits};
use baylee_account::{
    Error,
    clerk::Clerk,
    covers::{PROFILE_COVERS_LIVE, entry},
    decks::DeckSnapshot,
};
use bevy::prelude::*;
use std::sync::{Mutex, mpsc};

type Stamp = Vec<(String, u64, bool, Option<u32>)>;

enum Reply {
    Private,
    Revision(Option<u64>),
}

const RECHECK: f64 = 300.0;

#[derive(Default)]
pub(super) struct Keeper {
    session: Option<u64>,
    next: f64,
    busy: Option<Inbox<Result<Reply, Error>>>,
    sent: Option<Stamp>,
    revision: Option<u64>,
    check_at: f64,
    open: bool,
    stopped: bool,
}

impl Keeper {
    fn ready(&mut self, session: Option<u64>, public: Option<bool>, open: bool, now: f64) -> bool {
        if session != self.session {
            *self = Self {
                session,
                ..default()
            };
        }
        if open && !self.open {
            self.check_at = now;
            self.next = now;
        }
        self.open = open;
        if public == Some(false) {
            self.sent = None;
            self.revision = None;
            return false;
        }
        session.is_some() && self.busy.is_none() && !self.stopped && now >= self.next
    }

    fn due(&self, stamp: &Stamp, now: f64) -> bool {
        self.sent.as_ref() != Some(stamp) || now >= self.check_at
    }

    fn started(&mut self, stamp: Stamp, now: f64) {
        self.next = now + 30.0;
        self.check_at = now + RECHECK;
        if self.sent.as_ref() != Some(&stamp) {
            self.revision = None;
        }
        self.sent = Some(stamp);
    }

    fn finish(&mut self, reply: Result<Reply, Error>) {
        match reply {
            Ok(Reply::Revision(None)) => self.stopped = true,
            Ok(Reply::Revision(Some(revision))) => self.revision = Some(revision),
            Ok(Reply::Private) => self.revision = None,
            // A failed probe must not turn into a full publish on the next tick.
            Err(_) if self.revision.is_some() => (),
            Err(_) => self.sent = None,
        }
    }
}

fn cover(snapshot: &DeckSnapshot) -> Option<baylee_account::book::DeckCover> {
    let draft = &snapshot.draft;
    let format = baylee_cards::formats::canonical_format(&draft.format);
    let registration = || {
        baylee_cards::ranked::registration(
            format,
            &play_rows(&draft.cards).ok()?,
            &play_rows(&draft.sideboard).ok()?,
            &play_commanders(&draft.commanders).ok()?,
        )
        .ok()
    };
    let portrait = portraits::from_draft(draft);
    entry(
        snapshot.id,
        &draft.name,
        format,
        &portrait.digest,
        registration().map(|r| r.digest),
    )
}

fn needs_rebuild(known: u64, central: Option<u64>) -> bool {
    central.is_some_and(|revision| revision != known)
}

async fn reconcile(account: &mut Clerk, known: Option<u64>) -> Result<Reply, Error> {
    // Only a matching Central revision lets an unchanged shelf skip the read.
    if let Some(revision) = known {
        let current = account.cover_revision().await?;
        if !needs_rebuild(revision, current) {
            return Ok(Reply::Revision(current));
        }
    }
    let Some(heads) = account.cover_heads().await? else {
        return Ok(Reply::Private);
    };
    let mut covers = Vec::new();
    for &(id, revision) in &heads {
        let deck = account.deck_version(id, revision).await?;
        if deck.id != id || deck.revision != revision {
            return Err(Error::Conflict);
        }
        covers.extend(cover(&deck));
    }
    account
        .publish_covers(heads, covers)
        .await
        .map(Reply::Revision)
}

pub(super) fn keep(
    book: Res<Book>,
    state: Res<LobbyState>,
    reading: Res<crate::lobby::profilebook::Reading>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    time: Res<Time<Real>>,
    mut keeper: Local<Keeper>,
) {
    if !PROFILE_COVERS_LIVE {
        return;
    }
    let owner = book.owner.as_ref().filter(|h| h.is_active());
    let session = owner.map(super::central::Handle::library_epoch);
    if session == keeper.session
        && let Some(inbox) = keeper.busy.as_mut()
    {
        let Some(reply) = delivered(inbox, || Err(Error::Unavailable)) else {
            return;
        };
        keeper.busy = None;
        keeper.finish(reply);
    }
    let now = time.elapsed_secs_f64();
    let public = state
        .account
        .own
        .as_ref()
        .and_then(|own| own.public_page.told())
        .copied();
    let open = reading.own_chapter().is_some();
    if !keeper.ready(session, public, open, now) || state.central_terms_pending() {
        return;
    }
    let Some((owner, prefs)) = owner.zip(prefs.filter(|p| p.covers_saved())) else {
        return;
    };
    keeper.next = now + 1.0;
    let prefs = prefs.all();
    let stamp = state
        .lobby
        .decks()
        .iter()
        .map(|d| {
            let revision =
                d.id.parse()
                    .ok()
                    .and_then(|id| owner.listed_deck_revision(id).ok())
                    .unwrap_or_default();
            (
                d.id.clone(),
                revision,
                prefs.profile_covers.get(&d.id).copied().unwrap_or(true),
                prefs.deck_last_played.get(&d.id).copied(),
            )
        })
        .collect();
    if !keeper.due(&stamp, now) {
        return;
    }
    let known = keeper
        .revision
        .filter(|_| keeper.sent.as_ref() == Some(&stamp));
    let (tx, rx) = mpsc::sync_channel(1);
    if owner.submit(async move |account| {
        let _ = tx.send(reconcile(account, known).await);
    }) {
        keeper.started(stamp, now);
        keeper.busy = Some(Mutex::new(rx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_keeper_changes_central_while_the_local_shelf_stays_the_same() {
        let mut first = Keeper::default();
        let mut second = Keeper::default();
        let shelf = vec![("a".to_owned(), 1, true, None)];
        for device in [&mut first, &mut second] {
            assert!(device.ready(Some(1), Some(true), false, 0.0));
            device.started(shelf.clone(), 0.0);
            device.finish(Ok(Reply::Revision(Some(7))));
        }
        let hidden = vec![("a".to_owned(), 1, false, None)];
        assert!(second.due(&hidden, 30.0));
        second.started(hidden, 30.0);
        second.finish(Ok(Reply::Revision(Some(8))));
        assert!(!first.due(&shelf, 299.9));
        assert!(first.due(&shelf, 300.0));
        assert!(needs_rebuild(first.revision.unwrap(), second.revision));
        first.started(shelf.clone(), 300.0);
        first.finish(Ok(Reply::Revision(second.revision)));
        assert!(first.ready(Some(1), Some(true), true, 310.0));
        assert!(first.due(&shelf, 310.0));
        assert!(!needs_rebuild(first.revision.unwrap(), second.revision));
        first.started(shelf.clone(), 310.0);
        first.finish(Ok(Reply::Revision(second.revision)));
        assert!(first.ready(Some(1), Some(true), true, 344.0));
        assert!(!first.due(&shelf, 344.0));
    }

    #[test]
    fn only_a_failed_change_needs_a_retry_before_the_next_revision_check() {
        let mut first = Keeper::default();
        first.started(vec![], 0.0);
        first.finish(Ok(Reply::Revision(Some(4))));
        first.started(vec![], 300.0);
        first.finish(Err(Error::Unavailable));
        assert!(!first.due(&vec![], 330.0));
        assert!(first.due(&vec![], 600.0));
        let changed = vec![("a".to_owned(), 1, true, None)];
        first.started(changed.clone(), 601.0);
        first.finish(Err(Error::Conflict));
        assert!(first.due(&changed, 631.0));
    }

    #[test]
    fn private_and_signed_out_cannot_queue_a_replacement() {
        let mut keeper = Keeper::default();
        assert!(!keeper.ready(None, Some(true), false, 1.0));
        assert!(keeper.ready(Some(4), Some(true), false, 1.0));
        keeper.sent = Some(Vec::new());
        assert!(!keeper.ready(Some(4), Some(false), false, 2.0));
        assert!(keeper.sent.is_none());
        assert!(keeper.ready(Some(4), Some(true), false, 2.0));
        assert!(!keeper.ready(None, None, false, 3.0));
        assert_eq!(keeper.session, None);
    }

    #[test]
    fn one_write_at_a_time_and_an_old_central_waits_for_a_new_session() {
        let mut keeper = Keeper::default();
        assert!(keeper.ready(Some(1), None, false, 0.0));
        keeper.next = 30.0;
        assert!(!keeper.ready(Some(1), None, false, 29.9));
        keeper.busy = Some(Mutex::new(mpsc::sync_channel(1).1));
        assert!(!keeper.ready(Some(1), None, false, 31.0));
        keeper.busy = None;
        keeper.stopped = true;
        assert!(!keeper.ready(Some(1), None, false, 600.0));
        assert!(keeper.ready(Some(2), None, false, 601.0));
    }
}
