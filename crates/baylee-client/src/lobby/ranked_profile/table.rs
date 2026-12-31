//! Public competitive history and the deck brought to this table.
use super::{Book, MatchDeck, Profile, model};
use crate::hud::UiFonts;
use crate::hud::hint::seat::face;
use crate::insignia::{Insignia, Motif};
use crate::rank_art::table::SeatFrame;
use crate::{
    hud::{
        glyph,
        hint::seat::{Ranks, ReadingScale},
        icon_tf, palette, tf, tf_bold,
    },
    lobby::ranked::native::RankedSocket,
    rank_art::{RankArt, table::Standing as Decoration},
};
use baylee_account::ranked::{DeckPreview, Format, League, PreviewSource, Rank, Standing, Track};
use baylee_client_core::awards::Medal;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::shelf::format_label;
use baylee_client_core::manage::central::{Rated, SeatedPlayer};
use baylee_client_kit::elide::ElideText;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Rating {
    rank: Rank,
    elo: i32,
    /// How many of the ten placement games are played, where that is known.
    placements: Option<u8>,
    record: Option<[u32; 3]>,
}

impl From<&Standing> for Rating {
    fn from(s: &Standing) -> Self {
        Self {
            rank: s.rank,
            elo: s.elo,
            placements: Some(s.placement_games),
            record: (s.games > 0).then_some([s.wins, s.losses, s.draws]),
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::lobby) struct Record {
    player: Option<Rating>,
    deck: Option<Rating>,
    source: Option<PreviewSource>,
    deck_id: Option<[u8; 32]>,
    season: Option<[u32; 3]>,
    award: Option<(Rank, Track, Format)>,
}

/// What is known of the table beside its players' profiles: the rating the room
/// goes by, the decks seen there, and the ranked game an administrator follows.
pub(in crate::lobby) type TableTold<'w> = (
    Option<Res<'w, crate::lobby::ranked::native::RoomRating>>,
    Option<Res<'w, super::RoomDecks>>,
    Option<Res<'w, crate::lobby::manage::watched::Watched>>,
);

#[derive(Default, PartialEq, Eq, Resource)]
pub(in crate::lobby) struct Records(pub [Record; 8], pub [(String, String); 8]);

impl Record {
    pub(in crate::lobby) fn read(
        book: &Book,
        socket: Option<&RankedSocket>,
        handle: &str,
        seat: u8,
        ranked: Option<&MatchDeck<'_>>,
        casual: Option<DeckPreview>,
    ) -> Self {
        let local = socket.filter(|s| s.seat == seat);
        let profile = local
            .and_then(|_| book.own_profile_ref())
            .or_else(|| book.arrival_profile(handle));
        let preview = ranked
            .and_then(|d| d.preview)
            .or_else(|| casual.filter(|_| socket.is_none()));
        let mut view = Self::from_profile(profile, socket.map(|s| s.format), preview);
        if let Some(deck) = ranked.and_then(|d| d.standing) {
            view.deck = Some(Rating::from(deck));
            view.deck_id = deck.deck;
            view.source = Some(PreviewSource::Recorded);
            view.season = (deck.games > 0).then_some([deck.wins, deck.losses, deck.draws]);
        }
        view
    }

    /// What Central tells an administrator of a player of the ranked game they
    /// follow, with the best award of their public `profile`.
    pub(in crate::lobby) fn seated(player: &SeatedPlayer, profile: Option<&Profile>) -> Self {
        let rating = |of: Option<Rated>| {
            of.map(|of| Rating {
                rank: of.rank.unwrap_or(Rank {
                    league: League::Unranked,
                    division: None,
                    champion_place: None,
                }),
                elo: of.elo,
                placements: None,
                record: None,
            })
        };
        let deck = player.deck.as_ref().and_then(|deck| rating(deck.rating));
        Self {
            player: rating(player.rating),
            source: deck.is_some().then_some(PreviewSource::Recorded),
            deck,
            season: None,
            deck_id: None,
            award: Self::from_profile(profile, None, None).award,
        }
    }

    pub(super) fn from_profile(
        profile: Option<&Profile>,
        format: Option<Format>,
        preview: Option<DeckPreview>,
    ) -> Self {
        let player = profile.and_then(|p| p.player_standing(format));
        let deck = preview.map(|p| Rating {
            rank: p.rank,
            elo: p.elo,
            placements: Some(p.placement_games),
            record: None,
        });
        let award = profile
            .and_then(|p| {
                p.awards
                    .iter()
                    .filter(|a| a.rank.league != League::Unranked)
                    .min_by_key(|a| {
                        (
                            std::cmp::Reverse(a.rank.league),
                            a.rank.champion_place.unwrap_or(u8::MAX),
                            a.rank.division.unwrap_or(u8::MAX),
                            a.track,
                            a.format,
                        )
                    })
            })
            .map(|a| (a.rank, a.track, a.format));
        Self {
            player: player.map(Rating::from),
            deck,
            source: preview.map(|p| p.source),
            season: None,
            deck_id: None,
            award,
        }
    }

    pub(in crate::lobby) fn decoration(self) -> Decoration {
        Decoration {
            player: self.player.and_then(|p| model::frame(p.rank)),
            // An estimate never earns a frame on the library.
            deck: self
                .deck
                .filter(|d| {
                    d.rank.league != League::Unranked
                        && self.source == Some(PreviewSource::Recorded)
                })
                .and_then(|d| model::deck_frame(d.rank)),
        }
    }
}

#[cfg(test)]
mod checks;

#[cfg(test)]
pub(crate) fn install_links(app: &mut App) {
    app.init_resource::<super::Page>()
        .add_systems(Update, (doors::links, doors::open).chain());
}
pub(super) mod covers;
pub(super) mod doors;
mod draw;
#[cfg(feature = "dev-control")]
pub(crate) mod sample;
mod visit;
pub(crate) use visit::Preview;
#[cfg(feature = "dev-control")]
use visit::show;
pub(super) use visit::{Rest, inspect, rise};

#[allow(clippy::too_many_arguments)]
pub(in crate::lobby) fn mount(
    mut commands: Commands,
    records: Res<Records>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    duel: Option<Res<crate::Duel>>,
    book: Option<Res<Book>>,
    state: Option<Res<crate::lobby::LobbyState>>,
    host: Option<Res<crate::social::SocialHost>>,
    names: Query<&face::NameRow>,
    mut rows: Query<(Entity, Ref<Ranks>, &mut Node, Option<&ReadingScale>)>,
) {
    for (entity, row, mut node, reading) in &mut rows {
        if !row.is_added()
            && !records.is_changed()
            && !settings.is_changed()
            && !book.as_ref().is_some_and(Res::is_changed)
        {
            continue;
        }
        let at = usize::from(row.0.get());
        let Some(info) = records.0.get(at).copied() else {
            continue;
        };
        let (name, format) = &records.1[at];
        let key = duel
            .as_ref()
            .and_then(|d| d.display_statics())
            .and_then(|s| s.seats.iter().find(|s| s.player == row.0 && !s.guest))
            .map(|s| s.display_name.as_str());
        let commanders: Vec<_> = duel
            .as_ref()
            .and_then(|d| d.view.as_ref())
            .and_then(|v| v.seats.iter().find(|s| s.player == row.0))
            .into_iter()
            .flat_map(|s| &s.commanders)
            .map(|c| c.name.clone())
            .collect();
        let identities = commanders
            .iter()
            .filter_map(|name| baylee_cards::decks::by_name(name).and_then(baylee_cards::by_index))
            .fold(baylee_core::color::ColorSet::EMPTY, |set, def| {
                set.union(def.color_identity)
            });
        let identity = baylee_core::color::Color::ALL
            .into_iter()
            .filter(|c| identities.contains(*c))
            .map(baylee_core::color::Color::symbol)
            .collect();
        let printings = duel
            .as_ref()
            .and_then(|d| d.view.as_ref()?.seats.iter().find(|s| s.player == row.0))
            .into_iter()
            .flat_map(|s| &s.commanders)
            .filter_map(|c| {
                Some(
                    duel.as_ref()?
                        .display_statics()?
                        .print(c.card?.print)?
                        .scryfall_id
                        .clone(),
                )
            })
            .take(2)
            .collect();
        let mut card = Preview {
            printings,
            identity,
            key: key.map(str::to_owned),
            deck: name.clone(),
            format: format.clone(),
            commanders,
            record: Some(info),
            ..default()
        };
        if let Some(book) = &book {
            card.complete(book, state.as_deref(), host.as_deref());
        }
        if let Ok(row) = names.get(entity) {
            row.table_width(&mut commands, reading.map_or(1., |r| r.0), card.has_deck());
            card.arrange(
                &mut commands,
                *row,
                book.as_deref(),
                reading.map_or(1., |r| r.0),
            );
        }
        commands.entity(entity).despawn_children();
        node.display = if !names.contains(entity)
            && info == Record::default()
            && name.is_empty()
            && format.is_empty()
            && card.commanders.is_empty()
        {
            Display::None
        } else {
            Display::Flex
        };
        if node.display == Display::Flex {
            let lang = Lang::of(&settings.lang);
            draw::record(
                &mut commands,
                entity,
                &fonts,
                lang,
                reading.map_or(1., |r| r.0),
                &card,
                book.as_deref(),
            );
        }
    }
}
