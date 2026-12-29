//! Public competitive history and the deck brought to this table.
use super::{Book, MatchDeck, Profile, model};
use crate::hud::UiFonts;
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
}

impl From<&Standing> for Rating {
    fn from(s: &Standing) -> Self {
        Self {
            rank: s.rank,
            elo: s.elo,
            placements: Some(s.placement_games),
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::lobby) struct Record {
    player: Option<Rating>,
    deck: Option<Rating>,
    source: Option<PreviewSource>,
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
            })
        };
        let deck = player.deck.as_ref().and_then(|deck| rating(deck.rating));
        Self {
            player: rating(player.rating),
            source: deck.is_some().then_some(PreviewSource::Recorded),
            deck,
            season: None,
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
        let at = usize::from(row.0.get());
        let info = records.0.get(at).copied().unwrap_or_default();
        let caption = records
            .1
            .get(at)
            .filter(|(name, format)| !name.is_empty() || !format.is_empty());
        commands.entity(entity).despawn_children();
        node.display = if info == Record::default() && caption.is_none() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display == Display::None {
            continue;
        }
        let lang = Lang::of(&settings.lang);
        let scale = reading.map_or(1., |r| r.0);
        node.flex_direction = FlexDirection::Column;
        node.row_gap = px(5. * scale);
        if let Some((name, format)) = caption {
            deck_line(
                &mut commands,
                entity,
                &fonts,
                lang,
                scale,
                (name, format),
                info.season,
            );
        }
        if info == Record::default() {
            continue;
        }
        let tiles = commands
            .spawn((
                Node {
                    width: percent(100),
                    column_gap: px(5. * scale),
                    ..default()
                },
                ChildOf(entity),
                Pickable::IGNORE,
            ))
            .id();
        let deck_label = match info.source {
            None | Some(PreviewSource::Recorded) => Phrase::PlateDeckRank,
            Some(_) => Phrase::PlateEstimated,
        };
        for (rating, track, title) in [
            (info.player, Track::Player, Phrase::PlatePlayerRank),
            (info.deck, Track::Deck, deck_label),
        ] {
            if let Some(r) = rating {
                let score = if let (League::Unranked, Some(played)) = (r.rank.league, r.placements)
                {
                    format!("{played}/10")
                } else {
                    Phrase::RankedElo.fill(lang, &[&r.elo.to_string()])
                };
                tile(
                    &mut commands,
                    tiles,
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
                tiles,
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

fn deck_line(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    lang: Lang,
    scale: f32,
    (name, format): (&str, &str),
    season: Option<[u32; 3]>,
) {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                column_gap: px(8. * scale),
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(6. * scale), px(4. * scale)),
                border_radius: BorderRadius::all(px(6. * scale)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_INK.with_alpha(0.055)),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    commands.spawn((
        Text::new(glyph::LIBRARY.to_string()),
        icon_tf(fonts, 12. * scale),
        TextColor(palette::DIALOG_INK.with_alpha(0.78)),
        Pickable::IGNORE,
        ChildOf(row),
    ));
    let format = if format.is_empty() {
        String::new()
    } else {
        format_label(lang, format)
    };
    let title = match (format.as_str(), name) {
        ("", name) => name.to_owned(),
        (_, "") => format,
        _ => format!("{format} · {name}"),
    };
    let clip = commands
        .spawn((
            Node {
                min_width: px(0),
                flex_grow: 1.,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    commands.spawn((
        ElideText::new(&title),
        Text::new(title),
        TextLayout::no_wrap(),
        TextColor(palette::DIALOG_INK),
        tf_bold(fonts, 11.5 * scale),
        Pickable::IGNORE,
        ChildOf(clip),
    ));
    if let Some(stats) = season {
        for (total, word) in stats.into_iter().zip([
            Phrase::ArrivalWinsShort,
            Phrase::ArrivalLossesShort,
            Phrase::ArrivalDrawsShort,
        ]) {
            commands.spawn((
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
                Text::new(format!("{total} {}", word.text(lang))),
                TextLayout::no_wrap(),
                TextColor(palette::DIALOG_INK.with_alpha(0.80)),
                tf(fonts, 10.5 * scale),
                Pickable::IGNORE,
                ChildOf(row),
            ));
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
