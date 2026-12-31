//! A cover belongs to a public deck version. Room labels are usable only
//! when exactly one cover has that title and format.
use super::super::{Inbox, central, delivered};
use super::{Book, Preview, PreviewSource, Record, Track, model};
use crate::{lobby::thumbnails::artists::Lookup, rank_art::table::CoverArt};
use baylee_account::book::{PlayerDecks, PlayerSeasons, PublishedCover};

type Reply = (Option<PlayerDecks>, Option<PlayerSeasons>);

struct Position {
    format: baylee_account::ranked::Format,
    place: usize,
    players: Option<usize>,
}
use baylee_client_core::{
    images::{self, ArtSize, Face},
    lobby::shelf::DeckArt,
};
use bevy::prelude::*;

#[derive(Default)]
pub(in crate::lobby::ranked_profile) struct Covers {
    known: Vec<PublishedCover>,
    pending: Option<Inbox<Reply>>,
    places: Vec<Position>,
    next: f64,
}

pub(in crate::lobby::ranked_profile) fn read(book: &mut Book, key: Option<&str>, now: f64) {
    let Some(key) = key.filter(|k| model::valid_handle(k)) else {
        return;
    };
    let Some(entry) = book.known.get_mut(key).filter(|e| e.profile.is_some()) else {
        return;
    };
    let covers = &mut entry.covers;
    if let Some(rx) = &mut covers.pending {
        if let Some((reply, history)) = delivered(rx, Reply::default) {
            covers.pending = None;
            covers.next = now + super::super::LIFETIME;
            covers.known = reply.map_or_else(Vec::new, |p| p.covers);
            covers.places = history
                .into_iter()
                .flat_map(|h| h.seasons)
                .find(|s| {
                    entry
                        .profile
                        .as_ref()
                        .is_some_and(|p| p.season.id == s.season.id)
                })
                .into_iter()
                .flat_map(|s| s.formats)
                .filter_map(|f| {
                    Some(Position {
                        format: f.player.format,
                        place: usize::try_from(f.place?).ok()?,
                        players: f.players.and_then(|n| usize::try_from(n).ok()),
                    })
                })
                .collect();
            book.revision = book.revision.wrapping_add(1);
        }
    } else if now >= covers.next {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        covers.pending = Some(std::sync::Mutex::new(rx));
        let handle = key.to_owned();
        let _ = crate::beside::run("public-deck-covers", async move || {
            let reply = match central::errands() {
                Ok(worker) => {
                    let decks = worker.player_decks(handle.clone()).await.ok().flatten();
                    let seasons = worker.player_seasons(handle).await.ok().flatten();
                    (decks, seasons)
                }
                Err(_) => Reply::default(),
            };
            let _ = tx.send(reply);
        });
    }
}

fn choose<'a>(card: &Preview, list: &'a [PublishedCover]) -> Option<&'a PublishedCover> {
    if let Some(id) = card.record.and_then(|r| r.deck_id) {
        return list.iter().find(|c| c.deck == Some(id));
    }
    if card.social && card.room.is_none() && card.deck.is_empty() {
        return list.iter().max_by_key(|c| c.cover.last_played);
    }
    if card.deck.is_empty() || card.format.is_empty() {
        return None;
    }
    let mut matching = list
        .iter()
        .filter(|c| c.cover.name == card.deck && c.cover.format == card.format);
    let first = matching.next()?;
    matching.next().is_none().then_some(first)
}

pub(super) fn apply(card: &mut Preview, book: &Book) {
    let Some(entry) = card.key.as_ref().and_then(|k| book.known.get(k)) else {
        return;
    };
    let Some(profile) = entry.profile.as_ref() else {
        return;
    };
    if card.place.is_none() {
        let ladder = match card.record.and_then(|r| r.player) {
            Some(rating) => profile
                .formats
                .iter()
                .find(|s| s.track == Track::Player && s.rank == rating.rank && s.elo == rating.elo),
            None => profile.player_standing(None),
        };
        if let Some(position) = ladder.and_then(|ladder| {
            entry
                .covers
                .places
                .iter()
                .find(|p| p.format == ladder.format)
        }) {
            card.place = Some(position.place);
            card.total = position.players;
        }
    }
    let Some(published) = choose(card, &entry.covers.known) else {
        return;
    };
    let cover = &published.cover;
    card.identity = "WUBRG"
        .chars()
        .enumerate()
        .filter_map(|(i, c)| (cover.colours & (1 << i) != 0).then_some(c))
        .collect();
    if card.deck.is_empty() {
        card.deck.clone_from(&cover.name);
    }
    card.format.clone_from(&cover.format);
    if card.printings.is_empty() {
        card.printings.clone_from(&cover.commanders);
    }
    card.fallback.clone_from(&cover.printing);
    if let Some(standing) = profile
        .formats
        .iter()
        .find(|s| s.track == Track::Deck && s.deck.is_some() && s.deck == published.deck)
    {
        let info = card
            .record
            .get_or_insert_with(|| Record::from_profile(Some(profile), None, None));
        info.deck = Some(standing.into());
        info.source = Some(PreviewSource::Recorded);
    }
}

/// A missing credit or texture leaves the colour bands in place.
#[derive(Component)]
pub(in crate::lobby::ranked_profile) struct Picture {
    pub ids: Vec<String>,
    pub fallback: Option<String>,
    pub local: Option<DeckArt>,
    pub credit: Entity,
    pub partner: Entity,
    pub images: Vec<(Handle<Image>, String)>,
}

impl Picture {
    fn source(&self, lookup: &mut Lookup, id: &str) -> Option<DeckArt> {
        let url = images::art_url_at(&images::art_base(), id, Face::Front, ArtSize::ArtCrop)?;
        let artist = self
            .local
            .as_ref()
            .filter(|a| a.url == url && !a.artist.trim().is_empty())
            .map(|a| a.artist.clone())
            .or_else(|| lookup.credit(id))?;
        Some(DeckArt { url, artist })
    }

    /// None means a credit is still in the shelf queue. Consume each choice
    /// only once, so a failed texture can fall through to the published cover.
    fn next_sources(&mut self, lookup: &mut Lookup) -> Option<Vec<DeckArt>> {
        let pending = |id: &str, lookup: &Lookup| {
            id.len() == 36
                && uuid::Uuid::parse_str(id).is_ok_and(|v| !v.is_nil())
                && !lookup.missing(id)
        };
        let fits = |a: &DeckArt| !a.artist.trim().is_empty() && a.artist.chars().count() <= 32;
        let mut selected = Vec::new();
        for id in self.ids.iter().take(2) {
            if let Some(art) = self.source(lookup, id) {
                if fits(&art) {
                    selected.push(art);
                }
            } else if pending(id, lookup) {
                return None;
            }
        }
        self.ids.clear();
        if !selected.is_empty() {
            return Some(selected);
        }
        if let Some(art) = self.local.take().filter(fits) {
            return Some(vec![art]);
        }
        if let Some(id) = &self.fallback {
            let art = self.source(lookup, id);
            if art.is_none() && pending(id, lookup) {
                return None;
            }
            self.fallback = None;
            selected.extend(art.filter(fits));
        }
        Some(selected)
    }

    fn load(&mut self, server: &AssetServer, lookup: &mut Lookup) -> bool {
        if self.images.is_empty() {
            let Some(selected) = self.next_sources(lookup) else {
                return false;
            };
            self.images = selected
                .into_iter()
                .map(|a| (server.load(a.url), a.artist))
                .collect();
        }
        // Keep both handles alive. A credit appears only when its picture can be drawn.
        self.images
            .retain(|(h, _)| !server.load_state(h.id()).is_failed());
        if self.images.is_empty() && (self.local.is_some() || self.fallback.is_some()) {
            return false;
        }
        self.images.iter().all(|(h, _)| server.is_loaded(h.id()))
    }
}

pub(in crate::lobby::ranked_profile) fn paint(
    mut commands: Commands,
    mut art: Option<ResMut<Assets<CoverArt>>>,
    server: Option<Res<AssetServer>>,
    mut lookup: ResMut<Lookup>,
    mut labels: Query<&mut Text>,
    mut waiting: Query<(Entity, &mut Picture)>,
) {
    if waiting.is_empty() {
        return;
    }
    let (Some(art), Some(server)) = (art.as_mut(), server) else {
        return;
    };
    lookup.ready();
    for (entity, mut picture) in &mut waiting {
        #[cfg(feature = "dev-control")]
        if picture.ids.first().is_some_and(|id| id == "white") {
            // The default texture is solid white, the worst case for text contrast.
            commands
                .entity(entity)
                .insert(MaterialNode(art.add(CoverArt {
                    first: Handle::default(),
                    second: Handle::default(),
                    split: 0.,
                })))
                .remove::<Picture>();
            continue;
        }
        if !picture.load(&server, &mut lookup) {
            continue;
        }
        let Some((first, artist)) = picture.images.first() else {
            commands.entity(entity).remove::<Picture>();
            continue;
        };
        let b = picture.images.get(1);
        if let Ok(mut label) = labels.get_mut(picture.credit) {
            label.0.clone_from(artist);
        }
        if let Some((_, artist)) = b
            && let Ok(mut label) = labels.get_mut(picture.partner)
        {
            label.0.clone_from(artist);
        }
        let second = b.map_or_else(|| first.clone(), |(image, _)| image.clone());
        commands
            .entity(entity)
            .insert(MaterialNode(art.add(CoverArt {
                first: first.clone(),
                second,
                split: f32::from(b.is_some()),
            })))
            .remove::<Picture>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cover_waits_for_its_credit_and_a_bad_printing_does_not_wait_forever() {
        let mut lookup = Lookup::default();
        let id = uuid::Uuid::now_v7().to_string();
        let mut picture = Picture {
            ids: vec!["broken".into()],
            fallback: Some(id.clone()),
            local: None,
            credit: Entity::PLACEHOLDER,
            partner: Entity::PLACEHOLDER,
            images: Vec::new(),
        };
        // The test shelf never makes network requests.
        assert!(picture.next_sources(&mut lookup).is_none());
        assert_eq!(picture.fallback.as_deref(), Some(id.as_str()));
        picture.fallback = Some("broken".into());
        assert!(picture.next_sources(&mut lookup).unwrap().is_empty());
        assert!(picture.fallback.is_none());
    }

    fn cover(id: u8) -> PublishedCover {
        PublishedCover {
            deck: Some([id; 32]),
            cover: baylee_account::book::Cover {
                name: "Dusk".into(),
                format: "commander".into(),
                colours: 5,
                commanders: vec![],
                printing: None,
                last_played: Some(u32::from(id)),
            },
        }
    }

    #[test]
    fn only_a_matching_version_or_unambiguous_table_label_can_name_a_deck() {
        let covers = [cover(1), cover(2)];
        let mut card = Preview {
            deck: "Dusk".into(),
            format: "commander".into(),
            ..default()
        };
        assert!(choose(&card, &covers).is_none());
        assert!(choose(&card, &covers[..1]) == Some(&covers[0]));
        card.format = "standard".into();
        assert!(choose(&card, &covers[..1]).is_none());
        card.record = Some(Record {
            deck_id: Some([2; 32]),
            ..default()
        });
        assert!(choose(&card, &covers[..1]).is_none());
        assert!(choose(&card, &covers) == Some(&covers[1]));
    }

    #[test]
    fn only_a_social_card_can_use_a_recent_cover_outside_a_game() {
        let covers = [cover(4), cover(3)];
        let mut card = Preview::default();
        assert!(choose(&card, &covers).is_none());
        card.social = true;
        assert!(choose(&card, &covers) == Some(&covers[0]));
        assert!(choose(&card, &[]).is_none());
    }
}
