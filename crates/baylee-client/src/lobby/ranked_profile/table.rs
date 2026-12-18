//! Public competitive history and the local deck preview for one seat.
use super::{Book, Profile, model};
use crate::hud::UiFonts;
use crate::{
    hud::{
        hint::seat::{Ranks, ReadingScale},
        palette, tf, tf_bold,
    },
    lobby::ranked::native::RankedSocket,
    rank_art::{RankArt, table::Standing as Decoration},
};
use baylee_account::ranked::{DeckPreview, Format, League, PreviewSource, Rank, Standing, Track};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Rating {
    rank: Rank,
    elo: i32,
    placements: u8,
}

impl From<&Standing> for Rating {
    fn from(s: &Standing) -> Self {
        Self {
            rank: s.rank,
            elo: s.elo,
            placements: s.placement_games,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::lobby) struct Record {
    player: Option<Rating>,
    deck: Option<Rating>,
    source: Option<PreviewSource>,
    award: Option<(Rank, Track, Format)>,
}

#[derive(Default, PartialEq, Eq, Resource)]
pub(in crate::lobby) struct Records(pub [Record; 8]);

impl Record {
    pub(in crate::lobby) fn read(
        book: &Book,
        socket: Option<&RankedSocket>,
        handle: &str,
        seat: u8,
        casual: Option<DeckPreview>,
    ) -> Self {
        let local = socket.filter(|s| s.seat == seat);
        let profile = local
            .and_then(|_| book.own_profile_ref())
            .or_else(|| book.arrival_profile(handle));
        let preview = local
            .and_then(|s| s.arrival_deck.as_ref()?.rating)
            .filter(|p| Some(p.format) == socket.map(|s| s.format))
            .or_else(|| casual.filter(|_| socket.is_none()));
        Self::from_profile(profile, socket.map(|s| s.format), preview)
    }

    pub(super) fn from_profile(
        profile: Option<&Profile>,
        format: Option<Format>,
        preview: Option<DeckPreview>,
    ) -> Self {
        let standing = |track: Track, format: Option<Format>| {
            profile?
                .formats
                .iter()
                .filter(|s| s.track == track && format.is_none_or(|f| f == s.format))
                .max_by_key(|s| (s.rank.league, s.elo))
        };
        let player = profile.and_then(|p| p.player_standing(format));
        let deck = preview
            .map(|p| Rating {
                rank: p.rank,
                elo: p.elo,
                placements: p.placement_games,
            })
            .or_else(|| {
                // Preserve the existing deck ladder independently of the
                // cross-format portrait (which also considers divisions).
                let deck_format =
                    format.or_else(|| standing(Track::Player, None).map(|s| s.format));
                standing(Track::Deck, deck_format).map(Rating::from)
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
            award,
        }
    }

    pub(in crate::lobby) fn decoration(self) -> Decoration {
        Decoration {
            player: self.player.and_then(|p| model::frame(p.rank)),
            // A public profile's best deck belongs in the labelled history,
            // never on the library of an unidentified or estimated deck.
            deck: self
                .deck
                .filter(|_| self.source == Some(PreviewSource::Recorded))
                .and_then(|d| model::deck_frame(d.rank)),
        }
    }
}

pub(in crate::lobby) fn mount(
    mut commands: Commands,
    records: Res<Records>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    mut rows: Query<(Entity, Ref<Ranks>, &mut Node, Option<&ReadingScale>)>,
) {
    for (entity, row, mut node, reading) in &mut rows {
        if !row.is_added() && !records.is_changed() && !settings.is_changed() {
            continue;
        }
        let info = records
            .0
            .get(usize::from(row.0.get()))
            .copied()
            .unwrap_or_default();
        commands.entity(entity).despawn_children();
        node.display = if info == Record::default() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display == Display::None {
            continue;
        }
        let lang = Lang::of(&settings.lang);
        let scale = reading.map_or(1., |r| r.0);
        let deck_label = match info.source {
            None => Phrase::PlateBestDeck,
            Some(PreviewSource::Recorded) => Phrase::PlateDeckRank,
            Some(_) => Phrase::PlateEstimated,
        };
        for (rating, track, title) in [
            (info.player, Track::Player, Phrase::PlatePlayerRank),
            (info.deck, Track::Deck, deck_label),
        ] {
            if let Some(r) = rating {
                let score = if r.rank.league == League::Unranked {
                    format!("{}/10", r.placements)
                } else {
                    Phrase::RankedElo.fill(lang, &[&r.elo.to_string()])
                };
                tile(
                    &mut commands,
                    entity,
                    &fonts,
                    lang,
                    scale,
                    (title, r.rank, track, score),
                );
            }
        }
        if let Some((rank, track, format)) = info.award {
            tile(
                &mut commands,
                entity,
                &fonts,
                lang,
                scale,
                (
                    Phrase::PlateTopAward,
                    rank,
                    track,
                    model::format_name(format, lang).to_string(),
                ),
            );
        }
    }
}

fn tile(
    commands: &mut Commands,
    row: Entity,
    fonts: &UiFonts,
    lang: Lang,
    scale: f32,
    data: (Phrase, Rank, Track, String),
) {
    let (label, rank, track, value) = data;
    let tier = crate::feltmat::ranked_tier_index(rank.league);
    let metal = RankArt::tier_metal(tier);
    let gem = RankArt::tier_gem(tier);
    let tile = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(9)),
                padding: UiRect::axes(px(2), px(5)),
                ..default()
            },
            BackgroundColor(metal.with_alpha(0.048)),
            BorderColor::all(metal.with_alpha(0.35)),
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    let text = |c: &mut Commands, words: String, font: TextFont, ink: Color| {
        c.spawn((
            Text::new(words),
            font,
            TextLayout::justify(Justify::Center),
            TextColor(ink),
            Pickable::IGNORE,
            ChildOf(tile),
        ));
    };
    text(
        commands,
        label.text(lang).into(),
        tf(fonts, 9.5 * scale),
        palette::DIALOG_INK.with_alpha(0.90),
    );
    if let Some(badge) = model::badge(rank, track) {
        commands.spawn((
            badge,
            Node {
                width: px(46. * scale),
                height: px(46. * scale),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(tile),
        ));
    }
    text(
        commands,
        model::rank_name(rank, lang),
        tf_bold(fonts, 11. * scale),
        metal.mix(&palette::DIALOG_INK, 0.56),
    );
    text(
        commands,
        value,
        tf_bold(fonts, 10. * scale),
        gem.mix(&palette::DIALOG_INK, 0.58),
    );
}
