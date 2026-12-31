//! The index belongs to the season. Each curve spans only the games we saw.
use super::{
    At, FADED, Facts, Group, Hand, INK, Lang, Lead, Pen, Phrase, Point, SeasonPage, Side,
    format_name, pen,
};
use baylee_client_core::ranks::api::{Format, Season};
use bevy::prelude::*;
use time::OffsetDateTime;

fn dates(season: &Season, lang: Lang) -> Option<String> {
    let start = OffsetDateTime::from_unix_timestamp(season.starts).ok()?;
    let first = lang.month_name(start.month());
    let year = start.year();
    let Some(end) = season.ends else {
        return Some(format!("{first} {year}–"));
    };
    let end = OffsetDateTime::from_unix_timestamp(end.checked_sub(1)?).ok()?;
    let last = lang.month_name(end.month());
    Some(if year != end.year() {
        format!("{first} {year}–{last} {}", end.year())
    } else if start.month() == end.month() {
        format!("{first} {year}")
    } else {
        format!("{first}–{last} {year}")
    })
}

#[allow(clippy::cast_precision_loss)] // up to twelve seasons
pub(super) fn index<'a>(seasons: &'a [SeasonPage], index: usize, pen: &Pen) -> (Group<'a>, f32) {
    let mut right = Group::new(Side::Right, Phrase::BookYourSeasons.text(pen.lang));
    let compact = seasons
        .iter()
        .all(|s| pen.breadth_of(&s.season.name, 19.0) < pen.wide * 0.26);
    let columns = if compact { 3 } else { 2 };
    let height = pen.least(56.0, 40.0) / pen.s;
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
                let hand = if k == index { Hand::Name } else { Hand::Serif };
                let edge = p.px(8.0);
                let wide = cell - 2.0 * edge;
                p.name(c, row, (hand, 19.0, INK), name, (x + edge, 1.0, wide));
                let dates = dates(&other.season, p.lang).unwrap_or_default();
                let size = p.fitting(std::iter::once(dates.as_str()), wide, 14.0);
                p.name(
                    c,
                    row,
                    (Hand::Sans, size, FADED),
                    &dates,
                    (x + edge, 26.0, wide),
                );
                let at = pen::boxed(c, row, (x, 0.0, cell, p.px(height)));
                p.stop(
                    c,
                    at,
                    Lead::Season(k),
                    Point::plain(&format!("{name} {dates}")),
                );
            }
        });
    }
    let room = pen.tall - pen::HEAD - height * seasons.len().div_ceil(columns) as f32;
    (right, room)
}

struct Curve {
    format: Format,
    values: Vec<i32>,
    months: [Option<time::Month>; 2],
    games: u32,
}

impl Curve {
    fn new(facts: &Facts, format: Format, games: u32) -> Option<Self> {
        let points: Vec<_> = facts.games.iter().filter(|g| g.format == format).collect();
        if points.len() < 2 {
            return None;
        }
        let months = [points.first()?, points.last()?].map(|g| {
            OffsetDateTime::from_unix_timestamp(g.day?.checked_mul(86400)?)
                .ok()
                .map(OffsetDateTime::month)
        });
        Some(Self {
            format,
            values: points.iter().map(|g| g.elo).collect(),
            months,
            games,
        })
    }

    #[allow(clippy::cast_precision_loss)] // Elo and point positions on one curve
    fn draw(&self, c: &mut Commands, p: &Pen, row: Entity, w: f32, height: f32) {
        let points = &self.values;
        let low = points.iter().min().copied().unwrap_or_default();
        let high = points.iter().max().copied().unwrap_or_default();
        let peak = points.iter().position(|v| *v == high).unwrap_or_default();
        let rate = |value| p.lang.grouped(super::super::overview::positive(value));
        let compact = height < 128.0;
        let title = format_name(self.format, p.lang);
        let caption = if points.len() < usize::try_from(self.games).unwrap_or(usize::MAX) {
            Phrase::BookEloOfLast.fill(p.lang, &[&points.len().to_string()])
        } else {
            Phrase::BookEloCurve.text(p.lang).into()
        };
        let label = format!("{title} · {caption}");
        let left = p.least(54.0, 39.0);
        let top_units = if compact { 36.0 } else { 50.0 };
        let cw = w - left - p.px(9.0);
        let ch = p.px(height - top_units - 28.0);
        let peak_x = left + cw * peak as f32 / (points.len() - 1) as f32;
        let peak_y = p.px(top_units) + if high == low { ch } else { 0.0 };
        let label_x = peak_x.clamp(left + p.px(22.0), w - p.px(28.0));
        let on_left = compact && label_x < w * 0.5;
        let at = if on_left {
            At::Right(0.0)
        } else {
            At::Left(0.0)
        };
        let space = if compact {
            label_x.max(w - label_x) - p.px(36.0)
        } else {
            w
        };
        let size = p.fitting(std::iter::once(label.as_str()), space, 17.0);
        let label = if p.breadth_of(&label, size) > space {
            title
        } else {
            &label
        };
        p.word(c, row, (Hand::Strong, size, INK), label, (at, 3.0));
        for (value, at) in [(high, 0.0), (low, 1.0)] {
            if low == high && at == 0.0 {
                continue;
            }
            let top = p.px(top_units) + at * ch;
            p.ink(c, row, (left, top, cw, p.point), pen::HAIR);
            p.word(
                c,
                row,
                (Hand::Sans, 14.0, FADED),
                rate(value),
                (At::Left(0.0), top / p.s - 10.0),
            );
        }
        p.curve(
            c,
            row,
            (left, p.px(top_units), cw, ch),
            points,
            (low as f32, high as f32),
        );
        p.dot(c, row, Vec2::new(peak_x, peak_y), 5.5, p.ink);
        p.dot(c, row, Vec2::new(peak_x, peak_y), 3.2, pen::PAPER);
        p.under(
            c,
            row,
            (Hand::Bold, 14.0, p.ink),
            &rate(high),
            (label_x - p.px(28.0), top_units - 25.0, label_x + p.px(28.0)),
        );
        for (month, at) in self.months.iter().zip([At::Left(left), At::Right(0.0)]) {
            if let Some(month) = month {
                p.word(
                    c,
                    row,
                    (Hand::Sans, 14.0, FADED),
                    p.lang.month_name(*month),
                    (at, height - 23.0),
                );
            }
        }
    }
}

pub(super) fn figures<'a>(
    mut right: Group<'a>,
    room: f32,
    facts: &Facts,
    season: &'a SeasonPage,
    current: bool,
) -> Group<'a> {
    let curves: Vec<_> = season
        .formats
        .iter()
        .filter(|_| current)
        .filter_map(|f| Curve::new(facts, f.player.format, f.player.games))
        .collect();
    let n = f32::from(u8::try_from(curves.len()).unwrap_or_default());
    let full = room >= n * 150.0 + 156.0;
    let summary = if full {
        154.0
    } else if room >= n * 100.0 + 92.0 {
        90.0
    } else {
        0.0
    };
    let height = ((room - summary - 2.0) / n.max(1.0)).min(150.0);
    for curve in curves {
        let h = height.max(100.0);
        right = right.row(h, move |c, p, row, w| curve.draw(c, p, row, w, h));
    }
    if summary > 0.0 || n == 0.0 {
        let mut record = [0u32; 3];
        let mut games = 0u32;
        for f in &season.formats {
            let s = &f.player;
            games = games.saturating_add(s.games);
            for (total, count) in record.iter_mut().zip([s.wins, s.draws, s.losses]) {
                *total = total.saturating_add(count);
            }
        }
        let best = season.formats.iter().filter_map(|f| f.place(true)).min();
        right = right.row(summary.max(90.0), move |c, p, row, w| {
            p.ink(c, row, (0.0, p.px(12.0), w, p.point), pen::HAIR);
            let mut numbers = vec![(p.lang.grouped(games.into()), Phrase::BookGamesPlayed)];
            if let Some(share) = pen::share(record[0], games) {
                numbers.push((share, Phrase::BookWins));
            }
            if let Some(place) = best {
                numbers.push((format!("#{place}"), Phrase::BookBestEver));
            }
            if full && games > 0 {
                p.balance(c, row, (0.0, 94.0, w), record);
                p.word(
                    c,
                    row,
                    (Hand::Strong, 17.0, INK),
                    p.record(record),
                    (At::Left(0.0), 114.0),
                );
            }
            let pitch = w / if numbers.len() == 3 { 3.0 } else { 2.0 };
            for ((value, title), x) in numbers.into_iter().zip([0.0, pitch, pitch * 2.0]) {
                p.name(c, row, (Hand::Name, 25.0, p.ink), &value, (x, 23.0, pitch));
                p.name(
                    c,
                    row,
                    (Hand::Sans, 15.0, FADED),
                    title.text(p.lang),
                    (x, 56.0, pitch),
                );
            }
        });
    }
    right
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_end_at_new_year_is_still_december() {
        let season = Season {
            id: [0; 16],
            starts: 1_790_812_800,
            ends: Some(1_798_761_600),
            name: "S6".into(),
        };
        assert_eq!(dates(&season, Lang::De).as_deref(), Some("Okt.–Dez. 2026"));
    }
}
