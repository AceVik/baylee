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

mod charts;

pub(super) fn status(group: Group<'_>, state: Status) -> Group<'_> {
    match state {
        Status::Ready => group,
        Status::Reading => strokes(group, 66.0, 3),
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

pub(super) fn strokes(mut group: Group<'_>, height: f32, count: usize) -> Group<'_> {
    for index in 0..count {
        group = group.row(height, move |c, p, row, w| {
            let ink = INK.with_alpha(0.13);
            let wide = [0.56, 0.67, 0.49][index % 3];
            p.ink(c, row, (0.0, p.px(height * 0.23), w * wide, p.px(6.0)), ink);
            p.ink(c, row, (0.0, p.px(height * 0.52), w * 0.32, p.px(4.0)), ink);
            p.ink(c, row, (0.0, p.px(height - 3.0), w, p.point), pen::HAIR);
        });
    }
    group
}

pub(super) fn empty<'a>(group: Group<'a>, pen: &Pen, phrase: Phrase) -> Group<'a> {
    let high = (pen.tall - pen::HEAD - 5.0).max(100.0);
    group.message(phrase, high, move |c, p, row, w, line| {
        let y = high * 0.42;
        p.under(
            c,
            row,
            (Hand::Slant, 19.0, FADED),
            line.text(p.lang),
            (0.0, y, w),
        );
        p.flourish(c, row, (p.px(y + 54.0), w));
    })
}

pub(super) fn failed<'a>(group: Group<'a>, pen: &Pen) -> Group<'a> {
    let high = (pen.tall - pen::HEAD - 5.0).max(100.0);
    group.row(high, move |c, p, row, w| {
        let y = high * 0.5 - 55.0;
        p.under(
            c,
            row,
            (Hand::Serif, 19.0, INK),
            Phrase::BookReadError.text(p.lang),
            (0.0, y, w),
        );
        let again = Phrase::BookAgain.text(p.lang);
        let width = p.breadth_of(again, 16.0);
        let x = (w - width - p.px(10.0)) * 0.5;
        p.ink(c, row, (x, p.px(y + 70.0), width, p.point), p.ink);
        p.way(
            c,
            row,
            (again, p.ink),
            (At::Left(x), y + 46.0),
            Lead::Ask(Ask::Retry),
        );
    })
}

fn place(f: &Finish) -> Option<String> {
    f.place
        .map(|n| {
            f.players
                .map_or_else(|| format!("#{n}"), |total| format!("#{n} / {total}"))
        })
        .or_else(|| f.player.rank.champion_place.map(|n| format!("#{n}")))
}

fn against(facts: &Facts) -> Option<[u32; 3]> {
    let public = &facts.person.public;
    if facts.own() || public.history != Status::Ready || public.games.next.is_some() {
        return None;
    }
    let reader = public.reader.as_deref().filter(|r| *r != facts.handle)?;
    let mut record = [0; 3];
    for game in &public.games.games {
        if game.game_type == "Duel"
            && game.seats.len() == 2
            && game.seats.iter().enumerate().any(|(seat, other)| {
                seat != usize::from(game.seat) && other.name.as_deref() == Some(reader)
            })
        {
            record[match game.result {
                ReplayResult::Won => 0,
                ReplayResult::Draw => 1,
                ReplayResult::Lost => 2,
            }] += 1;
        }
    }
    (record != [0; 3]).then_some(record)
}

#[cfg(test)]
#[test]
fn only_the_complete_list_of_named_duels_counts() {
    use baylee_account::player_replays::{PlayerReplaySeat, ReplayParticipant};
    let mut facts = super::samples::visitor();
    let reader = "Laurel#0334";
    let seat = |name| PlayerReplaySeat {
        who: ReplayParticipant::Player,
        name,
    };
    let duel = PlayerReplay {
        game: uuid::Uuid::now_v7().to_string(),
        day: "2026-12-30".into(),
        format: None,
        kind: ReplayKind::Room,
        game_type: "Duel".into(),
        modes: vec![],
        seat: 1,
        result: ReplayResult::Won,
        elo_change: None,
        seats: vec![seat(Some(reader.into())), seat(Some(facts.handle.clone()))],
        watchable: false,
    };
    let mut room = duel.clone();
    room.seats.push(seat(None));
    room.game_type = "FreeForAll".into();
    let mut unnamed = duel.clone();
    unnamed.seats[0].name = None;
    let public = &mut facts.person.public;
    public.reader = Some(reader.into());
    public.games.games = vec![duel.clone(), room, unnamed];
    public.games.next = Some(duel.game.clone());
    assert_eq!(against(&facts), None);
    facts.person.public.games.next = None;
    facts.person.public.games.games.push(PlayerReplay {
        result: ReplayResult::Draw,
        ..duel
    });
    assert_eq!(against(&facts), Some([1, 1, 0]));
    for state in [Status::Reading, Status::Failed] {
        facts.person.public.history = state;
        assert_eq!(against(&facts), None);
    }
    facts.person.public.history = Status::Ready;
    facts.person.public.reader = Some(facts.handle.clone());
    assert_eq!(against(&facts), None);
}

pub(super) fn highlights<'a>(facts: &'a Facts, pen: &Pen) -> Group<'a> {
    let public = &facts.person.public;
    let current = facts.person.profile.as_ref().map(|p| p.season.id);
    let mut group = Group::new(Side::Right, Phrase::BookPlaces.text(pen.lang));
    let record = against(facts);
    let step = pen.least(24.0, 24.0) / pen.s;
    for title in [
        Phrase::BookThisSeason,
        Phrase::BookBestEver,
        Phrase::BookAgainstYou,
    ] {
        let this = title == Phrase::BookThisSeason;
        let info = if title == Phrase::BookAgainstYou {
            record.map(|r| pen.record(r))
        } else {
            public
                .seasons
                .iter()
                .filter(|s| !this || Some(s.season.id) == current)
                .flat_map(|s| s.formats.iter().map(move |f| (&s.season.name, f)))
                .filter_map(|(name, f)| Some((f.place(!this)?, name, f.player.format)))
                .min_by_key(|r| r.0)
                .map(|(n, name, format)| {
                    format!("#{n} · {} · {name}", format_name(format, pen.lang))
                })
        };
        if let Some(info) = info {
            group = group.row(step, move |c, p, row, w| {
                p.name(
                    c,
                    row,
                    (Hand::Sans, 17.0, FADED),
                    title.text(p.lang),
                    (0.0, 2.0, w * 0.43),
                );
                let size = p.fitting(std::iter::once(info.as_str()), w * 0.55, 18.0);
                p.name(
                    c,
                    row,
                    (Hand::Strong, size, INK),
                    &info,
                    (w * 0.44, 1.0, w * 0.56),
                );
            });
        }
    }
    if group.rows.is_empty() {
        group = if public.ranks == Status::Reading {
            strokes(group, step, 3)
        } else if public.ranks == Status::Ready {
            group.row(step, |c, p, row, _| {
                p.word(
                    c,
                    row,
                    (Hand::Slant, 16.0, FADED),
                    Phrase::BookNoPlace.text(p.lang),
                    (At::Left(0.0), 2.0),
                );
            })
        } else {
            status(group, public.ranks)
        };
    }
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
        if public.ranks == Status::Failed {
            return vec![failed(group, pen)];
        }
        if public.ranks == Status::Reading {
            let left = Group::new(Side::Left, Phrase::BookThisSeason.text(pen.lang));
            let right = Group::new(Side::Right, Phrase::BookYourSeasons.text(pen.lang));
            let h = standing_height(pen, 3, true);
            return vec![
                strokes(left, h, 3),
                strokes(right, pen.least(56.0, 40.0) / pen.s, 2),
            ];
        }
        if facts
            .person
            .profile
            .as_ref()
            .is_some_and(|p| p.formats.iter().any(|s| s.games > 0))
        {
            return super::ladder::groups(facts, pen);
        }
        return vec![empty(group, pen, Phrase::BookNoRanked)];
    }
    let mut groups = Vec::new();
    for (index, season) in public.seasons.iter().enumerate() {
        let current = facts
            .person
            .profile
            .as_ref()
            .is_some_and(|p| p.season.id == season.season.id);
        groups.push(standings(season, current, pen));
        let (index, room) = charts::index(&public.seasons, index, pen);
        let right = charts::figures(index, room, facts, season, current);
        groups.push(status(right, public.ranks));
    }
    groups
}

#[allow(clippy::cast_precision_loss)] // one row per played format
fn standing_height(pen: &Pen, formats: usize, current: bool) -> f32 {
    ((pen.tall - pen::HEAD - 8.0) / formats.max(1) as f32)
        .clamp(96.0, if current { 204.0 } else { 165.0 })
}

fn standings<'a>(season: &'a SeasonPage, current: bool, pen: &Pen) -> Group<'a> {
    let mut left = Group::new(Side::Left, &season.season.name);
    if current {
        left = left.aside(Phrase::BookThisSeason.text(pen.lang).into(), None);
    }
    let h = standing_height(pen, season.formats.len(), current);
    for f in &season.formats {
        left = left.row(h, move |c, p, row, w| {
            let s = &f.player;
            let badge = p.px((h * 0.84).min(146.0)).min(w * 0.32);
            let x = badge + p.px(12.0);
            let short = h < 147.0;
            let y = if short { 1.0 } else { 12.0 };
            p.standing(c, row, (badge * 0.5, p.px(h * 0.48), badge), s);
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

fn recording_day(day: &str, lang: Lang) -> Option<String> {
    let (year, rest) = day.split_once('-')?;
    let (month, day) = rest.split_once('-')?;
    let date = time::Date::from_calendar_date(
        year.parse().ok()?,
        time::Month::try_from(month.parse::<u8>().ok()?).ok()?,
        day.parse().ok()?,
    )
    .ok()?;
    Some(format!("{} {}", lang.month_day(date), date.year()))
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
    if public.games.games.is_empty() {
        match public.history {
            Status::Failed => return vec![failed(last, pen)],
            Status::Reading => return vec![strokes(last, 102.0, 3)],
            Status::Ready => (),
        }
    }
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
        last = empty(last, pen, Phrase::BookGamesClosed);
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
    let n = 3;
    let high = (if touch { 80.0 } else { 72.0 })
        + f32::from(u8::try_from(opponents.div_ceil(n)).unwrap_or(4)) * 30.0;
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
        let date_width = p.least(40.0, 27.0);
        let start = x + date_width;
        let end = if game.elo_change.is_some() {
            (w - p.least(110.0, 79.0)).min(start + p.px(226.0))
        } else if game.watchable && !facts.aside {
            w - p.least(110.0, 79.0)
        } else {
            w
        };
        p.name(c, row, (Hand::Strong, 20.0, INK), day, (x, 5.0, date_width));
        if !game.watchable {
            p.field(
                c,
                row,
                (x, 0.0, date_width, p.px(34.0)),
                Lead::Note,
                Point {
                    note: Some(super::Note {
                        title: recording_day(&game.day, p.lang).unwrap_or_else(|| game.day.clone()),
                        text: Phrase::BookNoRecording.text(p.lang).into(),
                        step: None,
                    }),
                    ..Point::plain(Phrase::BookNoRecording.text(p.lang))
                },
            );
        }
        let delta_width = if game.elo_change.is_some() {
            p.least(70.0, 51.0)
        } else {
            0.0
        };
        p.name(
            c,
            row,
            (Hand::Strong, 20.0, INK),
            &format,
            (start, 5.0, end - start - delta_width),
        );
        if let Some(delta) = game.elo_change {
            elo_change(c, p, row, end, won, delta);
        }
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

/// Give each sign the same advance, including the minus sign.
fn elo_change(c: &mut Commands, p: &Pen, row: Entity, end: f32, won: Option<bool>, delta: i32) {
    let ink = match won {
        Some(true) => INK,
        Some(false) => RED,
        None => FADED,
    };
    let pitch = p.size(18.0) * 0.58;
    let mut right = end;
    for digit in super::overview::signed(delta).chars().rev() {
        p.under(
            c,
            row,
            (Hand::Bold, 18.0, ink),
            &digit.to_string(),
            (right - pitch, 7.0, right),
        );
        right -= pitch;
    }
}

fn opponents_in(
    c: &mut Commands,
    p: &Pen,
    row: Entity,
    game: &PlayerReplay,
    (left, right): (f32, f32),
    columns: usize,
) {
    let listed = game
        .seats
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != usize::from(game.seat));
    let width = (right - left) / f32::from(u8::try_from(columns).unwrap_or(1));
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
