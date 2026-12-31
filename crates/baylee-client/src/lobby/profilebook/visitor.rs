//! Leaves which have no counterpart in the owner's journal.
use super::{
    Ask, Lead, Point, Reading, Root,
    facts::{Facts, Status},
    pen::{self, At, FADED, Group, Hand, INK, Pen, RED},
};
use crate::shellkit::avatar::PersonLink;
use baylee_account::player_replays::{PlayerReplay, ReplayKind, ReplayResult};
use baylee_client_core::{
    i18n::{Lang, Phrase},
    images::{self, ArtSize, Face},
    lobby::{
        profilebook::{
            Side,
            visit::{Finish, SeasonPage},
        },
        shelf::format_label,
    },
    ranks::{format_name, rank_name},
    replay::words::ReplayPhrase,
};
use bevy::prelude::*;

pub(super) fn status(group: Group<'_>, state: Status) -> Group<'_> {
    match state {
        Status::Ready => group,
        Status::Reading => group.quiet(Phrase::AdventLoading),
        Status::Failed => group.row(38.0, |c, p, row, w| {
            let again = Phrase::BookAgain.text(p.lang);
            let room = w - p.breadth_of(again, 16.0) - p.px(36.0);
            p.name(
                c,
                row,
                (Hand::Sans, 16.0, RED),
                Phrase::BookReadError.text(p.lang),
                (0.0, 4.0, room),
            );
            p.way(
                c,
                row,
                (again, p.ink),
                (At::Right(0.0), 4.0),
                Lead::Ask(Ask::Retry),
            );
        }),
    }
}

fn place(f: &Finish) -> Option<String> {
    f.place
        .map(|n| {
            f.players
                .map_or_else(|| format!("#{n}"), |total| format!("#{n} / {total}"))
        })
        .or_else(|| f.player.rank.champion_place.map(|n| format!("#{n}")))
}

pub(super) fn highlights(facts: &Facts) -> Group<'_> {
    let public = &facts.person.public;
    let current = facts.person.profile.as_ref().map(|p| p.season.id);
    let mut group = Group::bare(Side::Right);
    for (this, title) in [
        (true, Phrase::BookThisSeason),
        (false, Phrase::BookBestEver),
    ] {
        let best = public
            .seasons
            .iter()
            .filter(|s| !this || Some(s.season.id) == current)
            .flat_map(|s| s.formats.iter().map(move |f| (&s.season.name, f)))
            .filter_map(|(name, f)| Some((f.place(!this)?, name, f.player.format)))
            .min_by_key(|r| r.0);
        group = group.row(48.0, move |c, p, row, w| {
            if let Some((n, name, format)) = best {
                let info = format!("#{n} · {} · {name}", format_name(format, p.lang));
                p.name(
                    c,
                    row,
                    (Hand::Sans, 17.0, FADED),
                    title.text(p.lang),
                    (0.0, 10.0, w * 0.43),
                );
                p.name(
                    c,
                    row,
                    (Hand::Strong, 19.0, INK),
                    &info,
                    (w * 0.44, 8.0, w * 0.56),
                );
            }
        });
    }
    let mut record = [0; 3];
    if let Some(reader) = public.reader.as_deref().filter(|r| *r != facts.handle) {
        for g in &public.games.games {
            if g.seats.len() == 2 && g.seats.iter().any(|s| s.name.as_deref() == Some(reader)) {
                let index = match g.result {
                    ReplayResult::Won => 0,
                    ReplayResult::Draw => 1,
                    ReplayResult::Lost => 2,
                };
                record[index] += 1;
            }
        }
    }
    let group = group.row(48.0, move |c, p, row, w| {
        if record != [0; 3] {
            p.name(
                c,
                row,
                (Hand::Sans, 17.0, FADED),
                Phrase::BookAgainstYou.text(p.lang),
                (0.0, 10.0, w * 0.43),
            );
            p.name(
                c,
                row,
                (Hand::Strong, 19.0, INK),
                &p.record(record),
                (w * 0.44, 8.0, w * 0.56),
            );
        }
    });
    let Some((tag, add)) = &public.contact else {
        return group;
    };
    group.row(50.0, move |c, p, row, _| {
        use crate::social::drawer::DrawerPress;
        use baylee_client_core::social::ChatPhrase;
        p.way(
            c,
            row,
            (ChatPhrase::WhisperButton.text(p.lang), p.ink),
            (At::Left(0.0), 9.0),
            Lead::Contact(DrawerPress::Whisper(tag.clone())),
        );
        if *add {
            p.way(
                c,
                row,
                (ChatPhrase::AddFriendButton.text(p.lang), p.ink),
                (At::Right(0.0), 9.0),
                Lead::Contact(DrawerPress::AddRecent(facts.handle.clone())),
            );
        }
    })
}

pub(super) fn rankings<'a>(facts: &'a Facts, pen: &Pen) -> Vec<Group<'a>> {
    let public = &facts.person.public;
    if public.seasons.is_empty() {
        let group = Group::new(Side::Left, Phrase::BookYourSeasons.text(pen.lang));
        if public.ranks != Status::Ready {
            return vec![status(group, public.ranks)];
        }
        if facts
            .person
            .profile
            .as_ref()
            .is_some_and(|p| p.formats.iter().any(|s| s.games > 0))
        {
            return super::ladder::groups(facts, pen);
        }
        return vec![group.quiet(Phrase::BookNoRanked)];
    }
    let mut groups = Vec::new();
    for (index, season) in public.seasons.iter().enumerate() {
        let current = facts
            .person
            .profile
            .as_ref()
            .is_some_and(|p| p.season.id == season.season.id);
        groups.push(standings(season, current, pen));
        let (index, room) = season_index(&public.seasons, index, pen);
        let right = figures(index, room, facts, season, current);
        groups.push(status(right, public.ranks));
    }
    groups
}

#[allow(clippy::cast_precision_loss)] // one row per played format
fn standings<'a>(season: &'a SeasonPage, current: bool, pen: &Pen) -> Group<'a> {
    let mut left = Group::new(Side::Left, &season.season.name);
    if current {
        left = left.aside(Phrase::BookThisSeason.text(pen.lang).into(), None);
    }
    let h = ((pen.tall - pen::HEAD - 8.0) / season.formats.len().max(1) as f32)
        .clamp(96.0, if current { 204.0 } else { 165.0 });
    for f in &season.formats {
        left = left.row(h, move |c, p, row, w| {
            let s = &f.player;
            let badge = p.px((h * 0.84).min(146.0)).min(w * 0.32);
            let x = badge + p.px(12.0);
            let short = h < 147.0;
            let y = if short { 1.0 } else { 12.0 };
            p.insignia(c, row, (badge * 0.5, p.px(h * 0.48), badge), s.rank, false);
            let name = format_name(s.format, p.lang);
            p.name(
                c,
                row,
                (Hand::Bold, if short { 16.0 } else { 20.0 }, FADED),
                name,
                (x, y, w - x),
            );
            let rank = if s.placement_games < 10 {
                super::overview::placement(s, p.lang)
            } else {
                rank_name(s.rank, p.lang)
            };
            let rank = format!(
                "{rank} · {}",
                p.lang.grouped(super::overview::positive(s.elo))
            );
            let size = p.fitting(
                std::iter::once(rank.as_str()),
                w - x,
                if short {
                    19.0
                } else if current {
                    32.0
                } else {
                    26.0
                },
            );
            p.name(
                c,
                row,
                (Hand::Name, size, p.ink),
                &rank,
                (x, y + if short { 22.0 } else { 30.0 }, w - x),
            );
            let record = p.record([s.wins, s.draws, s.losses]);
            let record = format!(
                "{} {} · {record}",
                s.games,
                Phrase::BookGamesPlayed.text(p.lang)
            );
            p.name(
                c,
                row,
                (Hand::Sans, 16.0, INK),
                &record,
                (x, y + if short { 48.0 } else { 74.0 }, w - x),
            );
            if let Some(place) = place(f) {
                p.name(
                    c,
                    row,
                    (Hand::Strong, 18.0, INK),
                    &place,
                    (x, y + if short { 70.0 } else { 102.0 }, w - x),
                );
            }
            p.ink(c, row, (0.0, p.px(h - 2.0), w, 1.0), pen::HAIR);
        });
    }
    left
}

#[allow(clippy::cast_precision_loss)] // at most twelve seasons
fn season_index<'a>(seasons: &'a [SeasonPage], index: usize, pen: &Pen) -> (Group<'a>, f32) {
    let mut right = Group::new(Side::Right, Phrase::BookYourSeasons.text(pen.lang));
    let n = seasons.len();
    let compact = seasons
        .iter()
        .all(|s| pen.breadth_of(&s.season.name, 19.0) < pen.wide * 0.23);
    let columns = if compact { 3 } else { 2 };
    let height = ((pen.tall - pen::HEAD - 10.0) / n.div_ceil(columns) as f32).min(54.0);
    for (i, pair) in seasons.chunks(columns).enumerate() {
        right = right.row(height, move |c, p, row, w| {
            let cell = w / columns as f32;
            for (j, other) in pair.iter().enumerate() {
                let k = i * columns + j;
                let x = cell * j as f32;
                let name = &other.season.name;
                if index == k {
                    p.ink(
                        c,
                        row,
                        (x, 0.0, cell, p.px(height - 2.0)),
                        p.ink.with_alpha(0.10),
                    );
                    p.ink(c, row, (x, 0.0, p.px(3.0), p.px(height - 2.0)), p.ink);
                }
                p.name(
                    c,
                    row,
                    (
                        if k == index {
                            Hand::Strong
                        } else {
                            Hand::Serif
                        },
                        19.0,
                        INK,
                    ),
                    name,
                    (x + p.px(12.0), height * 0.18, cell - p.px(18.0)),
                );
                let at = pen::boxed(c, row, (x, 0.0, cell, p.px(height)));
                p.stop(c, at, Lead::Season(k), Point::plain(name));
            }
        });
    }
    let room = pen.tall - pen::HEAD - height * n.div_ceil(columns) as f32;
    (right, room)
}

#[allow(clippy::cast_precision_loss)] // drawing ratings in a small rectangle
fn figures<'a>(
    mut right: Group<'a>,
    room: f32,
    facts: &Facts,
    season: &'a SeasonPage,
    current: bool,
) -> Group<'a> {
    if !current && room > 106.0 {
        let totals = season.formats.iter().fold([0_u32; 4], |mut totals, f| {
            let s = &f.player;
            for (n, value) in totals.iter_mut().zip([s.games, s.wins, s.draws, s.losses]) {
                *n = n.saturating_add(value);
            }
            totals
        });
        right = right.row(100.0, move |c, p, row, w| {
            let [games, wins, draws, losses] = totals;
            let record = p.record([wins, draws, losses]);
            let played = format!(
                "{games} {} · {record}",
                Phrase::BookGamesPlayed.text(p.lang)
            );
            p.ink(c, row, (0.0, p.px(18.0), w, 1.0), pen::HAIR);
            p.name(c, row, (Hand::Strong, 22.0, p.ink), &played, (0.0, 38.0, w));
        });
    } else if current && room > 120.0 {
        let h = (room / season.formats.len().max(1) as f32).min(152.0);
        for f in &season.formats {
            let format = f.player.format;
            let points = facts.curve(format, 25);
            if points.len() < 2 || h < 70.0 {
                continue;
            }
            right = right.row(h, move |c, p, row, w| {
                let label = format!(
                    "{} · {} · {}",
                    format_name(format, p.lang),
                    Phrase::BookEloCurve.text(p.lang),
                    p.lang.grouped(super::overview::positive(f.player.elo))
                );
                p.name(c, row, (Hand::Strong, 17.0, INK), &label, (0.0, 8.0, w));
                let low = points.iter().min().copied().unwrap_or_default();
                let high = points.iter().max().copied().unwrap_or_default();
                p.curve(
                    c,
                    row,
                    (p.px(5.0), p.px(38.0), w - p.px(12.0), p.px(h - 50.0)),
                    &points,
                    (low as f32, high as f32),
                );
            });
        }
    }
    right
}

fn kind(game: &PlayerReplay, lang: Lang) -> String {
    let title = match game.game_type.as_str() {
        "Duel" => Phrase::PlayDuel,
        "FreeForAll" => Phrase::KindFreeForAll,
        "Teams" => Phrase::KindTeams,
        "TwoHeadedGiant" => Phrase::KindGiant,
        "Star" => Phrase::KindStar,
        "Emperor" => Phrase::RoleEmperor,
        "HiddenTeams" => Phrase::HiddenTeams,
        "Archenemy" => Phrase::Archenemy,
        "Traitor" => Phrase::KindTraitor,
        _ => Phrase::SheetOpenTable,
    };
    let mut words = vec![title.text(lang)];
    if game.kind == ReplayKind::Ranked {
        words.insert(0, Phrase::ManageKindRanked.text(lang));
    }
    for mode in &game.modes {
        let phrase = match mode.as_str() {
            "five_lands" => Phrase::ModeFiveLands,
            "same_deck" => Phrase::ModeSameDeck,
            "planechase" => Phrase::ModePlanechase,
            _ => continue,
        };
        words.push(phrase.text(lang));
    }
    words.join(" · ")
}

pub(super) fn games<'a>(facts: &'a Facts, pen: &Pen) -> Vec<Group<'a>> {
    let public = &facts.person.public;
    let mut groups = Vec::new();
    let mut month = None;
    for game in &public.games.games {
        let Some((date, day)) = game.day.rsplit_once('-') else {
            continue;
        };
        if month != Some(date) {
            month = Some(date);
            let label = date
                .split_once('-')
                .and_then(|(y, m)| {
                    let month = time::Month::try_from(m.parse::<u8>().ok()?).ok()?;
                    Some(format!("{} {y}", super::month(pen.lang, month)))
                })
                .unwrap_or_else(|| date.to_owned());
            groups.push(Group::new(Side::Left, label));
        }
        let Some(group) = groups.pop() else { continue };
        groups.push(game_row(group, facts, game, day, pen.touch));
    }
    let mut last = groups
        .pop()
        .unwrap_or_else(|| Group::new(Side::Left, Phrase::BookTabGames.text(pen.lang)));
    if public.games.next.is_some() && public.history == Status::Ready {
        last = last.row(42.0, |c, p, row, _| {
            p.way(
                c,
                row,
                (ReplayPhrase::OlderOnline.text(p.lang), p.ink),
                (At::Left(0.0), 5.0),
                Lead::Ask(Ask::Older),
            );
        });
    } else if public.games.games.is_empty() && public.history == Status::Ready {
        last = last.quiet(Phrase::BookGamesClosed);
    }
    groups.push(status(last, public.history));
    groups
}

fn game_row<'a>(
    group: Group<'a>,
    facts: &'a Facts,
    game: &'a PlayerReplay,
    day: &'a str,
    touch: bool,
) -> Group<'a> {
    let public = &facts.person.public;
    let opponents = game.seats.len().saturating_sub(1);
    let n = if touch { 2 } else { 3 };
    let high = 72.0 + f32::from(u8::try_from(opponents.div_ceil(n)).unwrap_or(4)) * 30.0;
    group.row(high, move |c, p, row, w| {
        let won = match game.result {
            ReplayResult::Won => Some(true),
            ReplayResult::Lost => Some(false),
            ReplayResult::Draw => None,
        };
        p.outcome(c, row, won, (p.px(15.0), p.px(21.0), p.px(28.0)));
        let x = p.px(40.0);
        let format = game
            .format
            .as_deref()
            .map_or_default(|f| format_label(p.lang, f));
        let delta = game
            .elo_change
            .map_or_default(|e| format!(" · {}", super::overview::signed(e)));
        p.name(
            c,
            row,
            (Hand::Strong, 20.0, INK),
            &format!("{day}   {format}{delta}"),
            (x, 5.0, w - x - p.px(96.0)),
        );
        let tape = if public.watching.as_ref() == Some(&game.game) {
            public.tape
        } else {
            Status::Ready
        };
        if game.watchable && !facts.aside && tape != Status::Reading {
            let action = if tape == Status::Failed {
                Phrase::BookAgain
            } else {
                Phrase::ListRead
            };
            p.way(
                c,
                row,
                (action.text(p.lang), p.ink),
                (At::Right(0.0), 9.0),
                Lead::Ask(Ask::Watch(game.game.clone())),
            );
        }
        let kind = match tape {
            Status::Reading => Phrase::AdventLoading.text(p.lang).into(),
            Status::Failed => Phrase::BookReadError.text(p.lang).into(),
            Status::Ready => kind(game, p.lang),
        };
        p.name(
            c,
            row,
            (
                Hand::Sans,
                16.0,
                if tape == Status::Failed { RED } else { FADED },
            ),
            &kind,
            (x, 36.0, w - x),
        );
        opponents_in(c, p, row, game, (x, w), n);
        p.ink(c, row, (0.0, p.px(high - 3.0), w, 1.0), pen::HAIR);
    })
}

fn opponents_in(
    c: &mut Commands,
    p: &Pen,
    row: Entity,
    game: &PlayerReplay,
    (left, right): (f32, f32),
    columns: usize,
) {
    let opponents = game.seats.len().saturating_sub(1);
    let listed = game
        .seats
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != usize::from(game.seat));
    let width =
        (right - left) / f32::from(u8::try_from(columns.min(opponents).max(1)).unwrap_or(1));
    for (at, (_, seat)) in listed.enumerate() {
        let x = left + width * f32::from(u8::try_from(at % columns).unwrap_or_default());
        let y = 61.0 + 30.0 * f32::from(u8::try_from(at / columns).unwrap_or_default());
        let name = seat
            .name
            .as_deref()
            .unwrap_or_else(|| Phrase::ProfilePlayer.text(p.lang));
        let ink = if seat.name.is_some() { p.ink } else { FADED };
        p.name(
            c,
            row,
            (Hand::Bold, 16.0, ink),
            name,
            (x, y, width - p.px(6.0)),
        );
        if let Some(handle) = &seat.name {
            let link = pen::boxed(c, row, (x, p.px(y - 3.0), width, p.px(29.0)));
            p.stop(
                c,
                link,
                Lead::Ask(Ask::Player(handle.clone())),
                Point::plain(name),
            );
            c.entity(link).insert(PersonLink::named(handle, false));
        }
    }
}

pub(super) fn print(
    c: &mut Commands,
    row: Entity,
    id: &str,
    area: (f32, f32, f32, f32),
    large: bool,
) -> Entity {
    let size = if large {
        ArtSize::Normal
    } else {
        ArtSize::Small
    };
    let (_, _, wide, tall) = area;
    // Keep the stamped leather under the print until its image arrives.
    // The full face always covers the stamp, including in the reader.
    let back = pen::boxed(c, row, area);
    let gold = Color::srgb(0.82, 0.64, 0.38);
    c.entity(back).insert((
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            Color::srgb(0.33, 0.19, 0.13).into(),
            Color::srgb(0.17, 0.086, 0.065).into(),
        ])),
        Pickable::IGNORE,
        Outline::new(px(1.0), px(-wide * 0.055), gold.with_alpha(0.68)),
        BoxShadow::new(INK.with_alpha(0.32), px(0), px(2), px(0), px(5)),
    ));
    for (n, ratio) in [0.41, 0.33, 0.12].into_iter().enumerate() {
        let edge = ratio * wide;
        let stamp = pen::boxed(
            c,
            back,
            ((wide - edge) * 0.5, (tall - edge) * 0.5, edge, edge),
        );
        c.entity(stamp).insert((
            Pickable::IGNORE,
            UiTransform::from_rotation(Rot2::degrees(if n == 1 { 0.0 } else { 45.0 })),
            Outline::new(px(1.0), px(0), gold.with_alpha(0.75)),
        ));
    }
    let hold = pen::boxed(c, row, area);
    c.entity(hold).insert(Pickable::IGNORE);
    if let Some(url) = images::art_url_at(&images::art_base(), id, Face::Front, size) {
        super::art::into(c, hold, url, Color::WHITE, None);
    }
    hold
}

#[derive(Component)]
pub(super) struct Enlarged(String);

pub(super) fn zoom(
    mut commands: Commands,
    reading: Res<Reading>,
    roots: Query<Entity, With<Root>>,
    old: Query<(Entity, &Enlarged)>,
) {
    let mut shown = false;
    for (e, id) in &old {
        if reading.zoom.as_ref() == Some(&id.0) {
            shown = true;
        } else {
            commands.entity(e).try_despawn();
        }
    }
    if shown {
        return;
    }
    let (Some(id), Some(mount), Ok(root)) = (&reading.zoom, &reading.mount, roots.single()) else {
        return;
    };
    let (w, h) = mount.window;
    let tall = (h * 0.87).min(w * 1.2);
    let wide = tall * 488.0 / 680.0;
    let sheet = commands
        .spawn((
            ChildOf(root),
            crate::lobby::home::full(),
            ZIndex(super::Z_TOP + 1),
            BackgroundColor(Color::BLACK.with_alpha(0.84)),
            Enlarged(id.clone()),
            Lead::Print(None),
            crate::ui_button::UiButton,
        ))
        .id();
    print(
        &mut commands,
        sheet,
        id,
        ((w - wide) * 0.5, (h - tall) * 0.5, wide, tall),
        true,
    );
}

#[derive(Component)]
pub(super) struct Strip;

#[derive(Component)]
pub(super) struct TimeLeft;

pub(crate) fn time_left(duel: &crate::Duel) -> Option<u32> {
    let view = duel.view.as_ref()?;
    duel.clock
        .shown()
        .into_iter()
        .chain(duel.seat_clocks.shown(view.awaiting.unwrap_or(view.active)))
        .min()
}

pub(super) fn turn_strip(
    mut commands: Commands,
    (reading, fonts): (Res<Reading>, Res<crate::hud::UiFonts>),
    roots: Query<Entity, With<Root>>,
    (duel, state): (
        Option<Res<crate::Duel>>,
        Option<Res<crate::lobby::LobbyState>>,
    ),
    strips: Query<Entity, With<Strip>>,
    mut clocks: Query<&mut Text, With<TimeLeft>>,
    mut last: Local<Option<(Entity, String, bool, Lang)>>,
) {
    let Some((duel, mount)) = duel.as_deref().zip(reading.mount.as_ref()) else {
        return;
    };
    let (Some(view), Ok(root)) = (duel.view.as_ref(), roots.single()) else {
        return;
    };
    if !reading.over || !reading.facts.aside || !state.is_some_and(|s| s.connected) {
        return;
    }
    let lang = reading.lang;
    let mine = view.awaiting == Some(view.seat);
    let name = duel
        .display_statics()
        .and_then(|s| s.seats.iter().find(|p| p.player == view.active))
        .map_or_else(
            || Phrase::ProfilePlayer.text(lang),
            |s| s.display_name.as_str(),
        );
    let label = format!("{} · {name}", Phrase::ActiveTurn.text(lang));
    let seconds = time_left(duel);
    let time = seconds.map_or_default(baylee_client_core::decisionclock::mmss);
    let key = (root, label, mine, lang);
    if last.as_ref() == Some(&key) && !strips.is_empty() {
        for mut text in &mut clocks {
            if text.0 != time {
                text.0.clone_from(&time);
            }
        }
        return;
    }
    for old in &strips {
        commands.entity(old).try_despawn();
    }
    let p = Pen::on(&fonts, lang, mount);
    let width = mount.window.0;
    let height = p.least(46.0, 32.0);
    let top = pen::boxed(&mut commands, root, (0.0, 0.0, width, height));
    commands.entity(top).insert((
        Strip,
        ZIndex(super::Z_TOP + 2),
        BackgroundColor(Color::srgb(0.08, 0.052, 0.035)),
    ));
    let gold = Color::srgb(1.0, 0.81, 0.51);
    let y = (height - p.size(18.0) * 1.25) * 0.5 / p.s;
    p.name(
        &mut commands,
        top,
        (Hand::Bold, 18.0, Color::WHITE),
        &key.1,
        (width * 0.04, y, width * 0.31),
    );
    let clock = p.word(
        &mut commands,
        top,
        (Hand::Bold, 18.0, gold),
        time,
        (At::Left(width * 0.37), y),
    );
    commands.entity(clock).insert(TimeLeft);
    if mine {
        p.name(
            &mut commands,
            top,
            (Hand::Bold, 18.0, gold),
            Phrase::YourMove.text(lang),
            (width * 0.49, y, width * 0.20),
        );
    }
    p.way(
        &mut commands,
        top,
        (Phrase::ShellReturnToTable.text(lang), gold),
        (At::Right(width * 0.05), y),
        Lead::Ask(Ask::Close),
    );
    *last = Some(key);
}
