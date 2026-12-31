//! The only path from a shelf to a public cover. The same switch guards
//! the account worker, the game and a league runner.
use crate::book::{Cover, DeckCover, valid_covers};
use uuid::Uuid;

/// On since Central's privacy notice of 2026-12-31 names the covers. The
/// website serves that notice before a program with this switch ships.
pub const PROFILE_COVERS_LIVE: bool = true;

/// Select print ids from the deck's portrait. Neither a row nor a card
/// name can be serialized through the result.
#[must_use]
pub fn entry(
    id: Uuid,
    name: &str,
    format: &str,
    portrait: &baylee_core::deckdigest::Digest,
    fingerprint: Option<[u8; 32]>,
) -> Option<DeckCover> {
    use std::fmt::Write as _;
    let mut commanders = Vec::new();
    for leader in &portrait.leaders {
        let print = &leader.scryfall_id;
        if !print.is_empty() && !commanders.contains(print) {
            commanders.push(print.clone());
        }
    }
    let printing = portrait
        .signature
        .as_ref()
        .filter(|s| commanders.is_empty() && !s.scryfall_id.is_empty())
        .map(|s| s.scryfall_id.clone());
    let colours = "WUBRG".chars().enumerate().fold(0, |mask, (i, ch)| {
        if portrait.identity.contains(ch) {
            mask | (1 << i)
        } else {
            mask
        }
    });
    let deck = DeckCover {
        id: id.to_string(),
        fingerprint: fingerprint.map(|bytes| {
            bytes.iter().fold(String::with_capacity(64), |mut text, b| {
                let _ = write!(text, "{b:02x}");
                text
            })
        }),
        cover: Cover {
            name: name.trim().to_owned(),
            format: format.to_owned(),
            colours,
            commanders,
            printing,
            last_played: None,
        },
    };
    valid_covers(std::slice::from_ref(&deck)).then_some(deck)
}

#[cfg(feature = "client")]
mod worker {
    use super::{DeckCover, PROFILE_COVERS_LIVE, Uuid};
    use crate::{
        Account, Error,
        book::{DeckCovers, MAX_COVERS},
        data::AccountData,
    };

    type Heads = Vec<(Uuid, u64)>;

    fn selected(prefs: &serde_json::Value, id: &str) -> bool {
        prefs.get("profile_covers").is_none_or(|switches| {
            switches
                .as_object()
                .is_some_and(|map| map.get(id).is_none_or(|v| v.as_bool() == Some(true)))
        })
    }

    fn reconcile<T>(
        live: bool,
        mut account: T,
        mut read: impl FnMut(&mut T) -> Result<Option<DeckCovers>, Error>,
        mut write: impl FnMut(&mut T, &DeckCovers) -> Result<Option<u64>, Error>,
    ) -> Result<Option<u64>, Error> {
        if !live {
            return Ok(None);
        }
        for attempt in 0..2 {
            let Some(current) = read(&mut account)? else {
                return Ok(None);
            };
            match write(&mut account, &current) {
                Err(Error::Conflict) if attempt == 0 => (),
                other => return other,
            }
        }
        Err(Error::Conflict)
    }

    impl Account {
        pub(crate) fn cover_revision(&self) -> Result<Option<u64>, Error> {
            if !PROFILE_COVERS_LIVE || self.older_central {
                return Ok(None);
            }
            Ok(self
                .session
                .own_deck_covers(&self.http)?
                .map(|list| list.revision))
        }

        fn latest_prefs(&mut self) -> Result<serde_json::Value, Error> {
            self.session.refresh(&self.http)?;
            Ok(AccountData::read(self.session.document())?.preferences)
        }

        /// Re-read the authoritative shelf and preferences before preparing
        /// covers. Never publish from a partial or stale on-screen list.
        /// # Errors
        /// An unreadable shelf or account stops the replacement.
        pub fn cover_heads(&mut self) -> Result<Option<Heads>, Error> {
            if !PROFILE_COVERS_LIVE
                || self.older_central
                || !self.session.public_page(&self.http)?
            {
                return Ok(None);
            }
            let prefs = self.latest_prefs()?;
            Ok(Some(
                self.list_decks()?
                    .into_iter()
                    .filter(|d| selected(&prefs, &d.id.to_string()))
                    .take(MAX_COVERS)
                    .map(|d| (d.id, d.revision))
                    .collect(),
            ))
        }

        /// Publish the complete selection. A conflict re-reads both the
        /// revision and the human's switches, never just the revision.
        /// Returns the confirmed revision, or None without a cover service.
        /// # Errors
        /// Invalid metadata, a changed shelf, failed transport or second conflict.
        pub fn publish_covers(
            &mut self,
            heads: &[(Uuid, u64)],
            covers: &[DeckCover],
        ) -> Result<Option<u64>, Error> {
            if !PROFILE_COVERS_LIVE || self.older_central {
                return Ok(None);
            }
            let ai = self.is_ai_runner();
            if !ai && !self.session.public_page(&self.http)? {
                return self.cover_revision();
            }
            let supported = reconcile(
                PROFILE_COVERS_LIVE,
                &mut *self,
                |a| a.session.own_deck_covers(&a.http),
                |a, current| {
                    let mut next = covers.to_vec();
                    if !ai {
                        if !a.session.public_page(&a.http)? {
                            return Ok(Some(current.revision));
                        }
                        let prefs = a.latest_prefs()?;
                        // A second device can add or enable a deck between reads.
                        // Do not replace the list until we have all of it.
                        let wanted: Heads = a
                            .list_decks()?
                            .into_iter()
                            .filter(|d| selected(&prefs, &d.id.to_string()))
                            .take(MAX_COVERS)
                            .map(|d| (d.id, d.revision))
                            .collect();
                        if wanted.iter().any(|head| !heads.contains(head)) {
                            return Err(Error::Conflict);
                        }
                        next.retain(|d| wanted.iter().any(|(id, _)| id.to_string() == d.id));
                        for d in &mut next {
                            d.cover.last_played = prefs["deck_last_played"][&d.id]
                                .as_u64()
                                .and_then(|n| u32::try_from(n).ok());
                        }
                    }
                    if current.covers == next {
                        return Ok(Some(current.revision));
                    }
                    a.session.put_deck_covers(&a.http, current.revision, &next)
                },
            )?;
            self.older_central = supported.is_none();
            Ok(supported)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use serde_json::json;

        #[test]
        fn a_print_is_the_only_part_of_a_card_on_the_wire() {
            use baylee_core::deckdigest::{Digest, Leader};
            let print = "705b4d97-2f50-47f7-9053-d748f4337553";
            let leader = Leader {
                name: "Secret title".into(),
                scryfall_id: print.into(),
                artist: "Private credit".into(),
                ..Default::default()
            };
            let mut portrait = Digest {
                identity: "UG".into(),
                copies: 97,
                leaders: vec![leader.clone()],
                ..Default::default()
            };
            let id = Uuid::from_u128(0x0195_8c3a_6c00_7000_8000_0000_0000_0001);
            for commander in [true, false] {
                if !commander {
                    portrait.signature = portrait.leaders.pop();
                }
                let entry = super::super::entry(id, "Wood", "commander", &portrait, Some([12; 32]))
                    .unwrap();
                let wire = serde_json::to_string(&entry).unwrap();
                assert!(wire.contains(print));
                for private in [
                    "Secret title",
                    "Private credit",
                    "copies",
                    "notes",
                    "cards",
                    "tags",
                    "folder",
                    "sideboard",
                ] {
                    assert!(!wire.contains(private));
                }
                assert_eq!(entry.cover.printing.is_none(), commander);
                assert_eq!(entry.cover.colours, 18);
            }
        }

        #[test]
        fn no_request_with_the_switch_off_or_after_a_refusal() {
            assert_eq!(
                reconcile(false, (), |()| panic!(), |(), _| panic!()),
                Ok(None)
            );
            assert_eq!(
                reconcile(true, (), |()| Ok(None), |(), _| panic!()),
                Ok(None)
            );
        }

        #[test]
        fn conflicts_read_again_exactly_once() {
            let mut revision = 0;
            let mut tried = Vec::new();
            assert_eq!(
                reconcile(
                    true,
                    (),
                    |()| {
                        revision += 1;
                        Ok(Some(DeckCovers {
                            revision,
                            covers: vec![],
                        }))
                    },
                    |(), current| {
                        tried.push(current.revision);
                        Err(Error::Conflict)
                    }
                ),
                Err(Error::Conflict)
            );
            assert_eq!(tried, [1, 2]);
        }

        #[test]
        fn independent_changes_on_two_devices_survive_first_save() {
            let mine = json!({"profile_covers":{"a":false}});
            let other = json!({"profile_covers":{"b":false}});
            let both = crate::said::merge(&json!({}), &mine, &other).unwrap();
            assert!(!selected(&both, "a") && !selected(&both, "b") && selected(&both, "c"));
            let on = json!({"profile_covers":{"a":true}});
            let result = crate::said::merge(&mine, &on, &both).unwrap();
            assert!(selected(&result, "a") && !selected(&result, "b"));
        }
    }
}
