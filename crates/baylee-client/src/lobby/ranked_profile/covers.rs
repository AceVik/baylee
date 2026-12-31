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

#[derive(Default)]
pub(super) struct Keeper {
    session: Option<u64>,
    next: f64,
    busy: Option<Inbox<Result<bool, Error>>>,
    sent: Option<Stamp>,
    stopped: bool,
}

impl Keeper {
    fn ready(&mut self, session: Option<u64>, public: Option<bool>, now: f64) -> bool {
        if session != self.session {
            *self = Self {
                session,
                ..default()
            };
        }
        if public == Some(false) {
            self.sent = None;
            return false;
        }
        session.is_some() && self.busy.is_none() && !self.stopped && now >= self.next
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

async fn reconcile(account: &mut Clerk) -> Result<bool, Error> {
    let Some(heads) = account.cover_heads().await? else {
        return Ok(true);
    };
    let mut covers = Vec::new();
    for &(id, revision) in &heads {
        let deck = account.deck_version(id, revision).await?;
        if deck.id != id || deck.revision != revision {
            return Err(Error::Conflict);
        }
        covers.extend(cover(&deck));
    }
    account.publish_covers(heads, covers).await
}

pub(super) fn keep(
    book: Res<Book>,
    state: Res<LobbyState>,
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
        match reply {
            Ok(false) => keeper.stopped = true,
            Err(_) => keeper.sent = None,
            Ok(true) => (),
        }
    }
    let now = time.elapsed_secs_f64();
    let public = state
        .account
        .own
        .as_ref()
        .and_then(|own| own.public_page.told())
        .copied();
    if !keeper.ready(session, public, now) || state.central_terms_pending() {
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
    if keeper.sent.as_ref() == Some(&stamp) {
        return;
    }
    let (tx, rx) = mpsc::sync_channel(1);
    if owner.submit(async move |account| {
        let _ = tx.send(reconcile(account).await);
    }) {
        keeper.next = now + 30.0;
        keeper.sent = Some(stamp);
        keeper.busy = Some(Mutex::new(rx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_signed_out_cannot_queue_a_replacement() {
        let mut keeper = Keeper::default();
        assert!(!keeper.ready(None, Some(true), 1.0));
        assert!(keeper.ready(Some(4), Some(true), 1.0));
        keeper.sent = Some(Vec::new());
        assert!(!keeper.ready(Some(4), Some(false), 2.0));
        assert!(keeper.sent.is_none());
        assert!(keeper.ready(Some(4), Some(true), 2.0));
        assert!(!keeper.ready(None, None, 3.0));
        assert_eq!(keeper.session, None);
    }

    #[test]
    fn one_write_at_a_time_and_an_old_central_waits_for_a_new_session() {
        let mut keeper = Keeper::default();
        assert!(keeper.ready(Some(1), None, 0.0));
        keeper.next = 30.0;
        assert!(!keeper.ready(Some(1), None, 29.9));
        keeper.busy = Some(Mutex::new(mpsc::sync_channel(1).1));
        assert!(!keeper.ready(Some(1), None, 31.0));
        keeper.busy = None;
        keeper.stopped = true;
        assert!(!keeper.ready(Some(1), None, 600.0));
        assert!(keeper.ready(Some(2), None, 601.0));
    }
}
