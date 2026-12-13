//! A season is server-owned. Bars are explicitly the locally observed subset,
//! separately scoped by season and format, and each tap inspects one receipt.
use super::super::journal::{Choice, Game, Journal, Stats};
use super::{
    Kit, Phrase, Profile, Track, gallery, label, model, row, section, showcase::button, standing,
    standing_icon, tokens,
};
use crate::{
    hud::glyph,
    lobby::{LobbyState, advent, parts, replays},
};
use baylee_account::{
    advent::collection::Source,
    ranked::{Format, Outcome, Season},
};
use bevy::prelude::*;

pub(super) fn draw(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    p: &Profile,
    j: &Journal,
    state: &LobbyState,
    items: Option<&advent::Book>,
) {
    let lang = kit.lang();
    let format = j.format(p);
    seasons(c, parent, kit, &p.season, j);
    let tabs = gallery(c, parent, kit);
    for (i, f) in Format::ALL.into_iter().enumerate() {
        button(
            c,
            tabs,
            kit,
            model::format_name(f, lang),
            Choice::Format(f),
            format == f,
            ("format", i),
        );
    }
    if j.archive.reading() {
        label(
            c,
            tabs,
            kit,
            Phrase::ChallengeLoading.text(lang),
            tokens::MUTED,
        );
    }
    let Some(profile) = j.archive.profile(p) else {
        return;
    };
    let season = &profile.season;
    let games = j
        .data
        .games
        .iter()
        .copied()
        .filter(|g| g.format == format && g.in_season(season))
        .collect::<Vec<_>>();
    let chart = section(c, parent, kit, Phrase::ProfileJourney.text(lang));
    if games.is_empty() {
        label(
            c,
            chart,
            kit,
            if j.archive.selected.is_some() {
                Phrase::ProfileDeviceHistory
            } else {
                Phrase::ProfileNoHistory
            }
            .text(lang),
            tokens::MUTED,
        );
    } else {
        history(c, chart, kit, &games, j, state);
    }
    let heading = if j.archive.selected.is_some() {
        Phrase::ProfileSeasonFinish
    } else {
        Phrase::ProfileSeason
    };
    let summary = section(
        c,
        parent,
        kit,
        &format!("{} · {}", season.name, heading.text(lang)),
    );
    for (slot, track) in [Track::Player, Track::Deck].into_iter().enumerate() {
        let record = profile
            .formats
            .iter()
            .find(|r| r.format == format && r.track == track);
        if track == Track::Player || record.is_some() {
            standing(c, summary, kit, format, track, record);
            if let Some(position) = j.archive.positions[slot] {
                label(
                    c,
                    summary,
                    kit,
                    &format!("{}  #{position}", Phrase::ProfileLeaguePosition.text(lang)),
                    tokens::GOLD,
                );
            }
        }
    }
    if let Some(items) = items {
        rewards(c, parent, kit, items, season);
    }
}

/// Keep the current season and the selected season's neighbours in reach.
/// A long career should not push the chart below a wall of season names.
fn seasons(c: &mut Commands, parent: Entity, kit: Kit, current: &Season, j: &Journal) {
    let nav = gallery(c, parent, kit);
    let archive = &j.archive;
    let selected = archive
        .seasons
        .iter()
        .position(|s| Some(s.id) == archive.selected)
        .unwrap_or_default();
    let first = selected
        .saturating_sub(1)
        .min(archive.seasons.len().saturating_sub(3));
    for (i, s) in std::iter::once(current)
        .chain(archive.seasons.iter().skip(first).take(3))
        .enumerate()
    {
        let id = (i != 0).then_some(s.id);
        let mut name = s.name.chars().take(24).collect::<String>();
        if name.len() < s.name.len() {
            name.push('…');
        }
        button(
            c,
            nav,
            kit,
            &name,
            Choice::Season(id),
            id == archive.selected,
            ("season", i),
        );
    }
}

fn rewards(c: &mut Commands, parent: Entity, kit: Kit, items: &advent::Book, season: &Season) {
    let mut group = None;
    for (i, item) in items
        .inventory()
        .iter()
        .filter(|item| {
            matches!(item.source, Source::Ranked { .. })
                && item.earned_at >= season.starts
                && season.ends.is_none_or(|end| item.earned_at < end)
        })
        .enumerate()
    {
        let panel = *group.get_or_insert_with(|| {
            section(
                c,
                parent,
                kit,
                Phrase::ProfileSeasonRewards.text(kit.lang()),
            )
        });
        button(
            c,
            panel,
            kit,
            advent::collection::title(item, kit.lang()),
            Choice::Reward(item.id),
            false,
            ("reward", i),
        );
    }
}

fn history(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    games: &[Game],
    j: &Journal,
    state: &LobbyState,
) {
    let lang = kit.lang();
    bests(c, parent, kit, Stats::over(games));
    let index = games
        .iter()
        .position(|g| Some(g.id) == j.selected)
        .unwrap_or(games.len() - 1);
    let game = games[index];
    let span = if matches!(
        kit.m.frame,
        crate::shellkit::Frame::Compact | crate::shellkit::Frame::Phone
    ) {
        5
    } else {
        8
    };
    let range = window(games.len(), index, span);
    chart(c, parent, kit, &games[range.clone()], game);
    details(c, parent, kit, game);
    let nav = gallery(c, parent, kit);
    if range.start > 0 {
        button(
            c,
            nav,
            kit,
            Phrase::ChallengePrevious.text(lang),
            Choice::Match(games[range.start - 1].id),
            false,
            ("record", 0),
        );
    }
    label(
        c,
        nav,
        kit,
        &format!("{} / {}", index + 1, games.len()),
        tokens::MUTED,
    );
    if range.end < games.len() {
        button(
            c,
            nav,
            kit,
            Phrase::ChallengeNext.text(lang),
            Choice::Match(games[range.end].id),
            false,
            ("record", 1),
        );
    }
    if replays::for_ranked(state, game.replay_id, game.seat).is_some() {
        button(
            c,
            nav,
            kit,
            Phrase::Watch.text(lang),
            Choice::Replay(game.id),
            false,
            ("record", 2),
        );
    }
    label(
        c,
        parent,
        kit,
        Phrase::ProfileDeviceHistory.text(lang),
        tokens::MUTED,
    );
}

fn bests(c: &mut Commands, parent: Entity, kit: Kit, stats: Stats) {
    let lang = kit.lang();
    let bar = gallery(c, parent, kit);
    if let Some(peak) = stats.peak {
        parts::stat(
            c,
            bar,
            kit,
            glyph::CROWN,
            &peak.to_string(),
            Phrase::ProfileBestElo.text(lang),
        );
    }
    if let Some(gain) = stats.gain {
        parts::stat(
            c,
            bar,
            kit,
            glyph::BULLSEYE,
            &format!("+{gain}"),
            Phrase::ProfileBiggestGain.text(lang),
        );
    }
    parts::stat(
        c,
        bar,
        kit,
        glyph::TROPHY,
        &stats.best.to_string(),
        Phrase::ShellProfileStreak.text(lang),
    );
    label(
        c,
        bar,
        kit,
        &Phrase::DecksStreak.fill(lang, &[&stats.streak.to_string()]),
        tokens::ACCENT,
    );
}

/// Pages are anchored at the newest result, so the latest page is full.
fn window(len: usize, index: usize, span: usize) -> std::ops::Range<usize> {
    let last = len - (len - 1 - index) / span * span;
    last.saturating_sub(span)..last
}

fn chart(c: &mut Commands, parent: Entity, kit: Kit, slice: &[Game], game: Game) {
    let min = slice.iter().map(|g| g.elo).min().unwrap_or(game.elo);
    let max = slice.iter().map(|g| g.elo).max().unwrap_or(game.elo);
    let graph = row(c, parent, kit);
    for (i, g) in slice.iter().enumerate() {
        let selected = g.id == game.id;
        let box_ = c
            .spawn((
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: kit.m.px(44.),
                    height: kit.m.px(104.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::End,
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(kit.m.px(6.)),
                    ..default()
                },
                BackgroundColor(tokens::PANEL),
                Choice::Match(g.id),
                crate::lobby::hint::HoverHint(receipt(*g, kit.lang())),
                Pickable::default(),
                bevy::picking::hover::PickingInteraction::default(),
            ))
            .id();
        c.entity(graph).add_child(box_);
        crate::lobby::orders::item(c, box_, &super::ORDER, "match", i);
        let tint = if selected {
            tokens::GOLD
        } else if g.delta < 0 {
            tokens::DANGER
        } else {
            tokens::ACCENT
        };
        label(c, box_, kit, &g.elo.to_string(), tint);
        let bar = c
            .spawn((
                Node {
                    width: percent(64),
                    height: kit.m.px(height(g.elo, min, max)),
                    border_radius: BorderRadius::all(kit.m.px(5.)),
                    ..default()
                },
                BackgroundColor(tint),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(box_).add_child(bar);
    }
}

fn receipt(game: Game, lang: super::Lang) -> String {
    let verdict = if game.won() {
        Phrase::RankedWon
    } else if game.result == Outcome::Draw {
        Phrase::RankedDrawn
    } else {
        Phrase::RankedLost
    };
    Phrase::RankedReceipt.fill(
        lang,
        &[
            model::format_name(game.format, lang),
            verdict.text(lang),
            &format!("{:+}", game.delta),
            &game.elo.to_string(),
        ],
    )
}

fn details(c: &mut Commands, parent: Entity, kit: Kit, game: Game) {
    let lang = kit.lang();
    let details = gallery(c, parent, kit);
    standing_icon(c, details, kit, game.rank, Track::Player);
    label(c, details, kit, &receipt(game, lang), tokens::INK);
    label(
        c,
        details,
        kit,
        &format!(
            "{} · {:+} · {} Elo",
            Phrase::ProfileDeck.text(lang),
            game.deck_delta,
            game.deck_elo
        ),
        tokens::ACCENT,
    );
    if let Ok(t) = time::OffsetDateTime::from_unix_timestamp(game.observed) {
        label(
            c,
            details,
            kit,
            &format!("{} · {:02}:{:02}", t.date(), t.hour(), t.minute()),
            tokens::MUTED,
        );
    }
}

fn height(elo: i32, min: i32, max: i32) -> f32 {
    let range = i64::from(max) - i64::from(min);
    if range <= 0 {
        return 44.;
    }
    let rise = (i64::from(elo) - i64::from(min)).clamp(0, range);
    14. + f32::from(u8::try_from(rise * 60 / range).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::{height, window};
    #[test]
    fn every_column_is_reachable_without_a_blank_or_duplicate_page() {
        for span in [5, 8] {
            for len in 1..=512 {
                for index in 0..len {
                    let r = window(len, index, span);
                    assert!(r.contains(&index) && r.len() <= span && r.end <= len);
                    if r.start > 0 {
                        assert_eq!(window(len, r.start - 1, span).end, r.start);
                    }
                    if r.end < len {
                        assert_eq!(window(len, r.end, span).start, r.end);
                    }
                }
            }
        }
    }
    #[test]
    fn level_and_extreme_ratings_fit_the_chart() {
        assert!(height(i32::MIN, i32::MIN, i32::MAX) > 0.);
        assert!(height(i32::MAX, i32::MIN, i32::MAX) <= 74.);
        assert!(height(1200, 1200, 1200).is_finite());
    }
}
