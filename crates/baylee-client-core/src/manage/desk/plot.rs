//! The arithmetic of a chart: how high its axis goes, where its lines are and
//! which places have room for their name.

use super::sheet::{Plot, Scale, Shape};

/// How a chart's values lie on its height.
#[derive(Clone, Debug, PartialEq)]
pub struct Axis {
    /// The value at the foot.
    pub least: f64,
    /// The value at the top.
    pub most: f64,
    /// Where a line is drawn and named, from the foot up.
    pub lines: Vec<f64>,
}

impl Axis {
    /// Where `value` is, from 0 at the foot to 1 at the top.
    #[must_use]
    pub fn share(&self, value: f64) -> f64 {
        let span = self.most - self.least;
        if span > 0.0 {
            ((value - self.least) / span).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The limit of `plot`, where it lies within: one far above what is
    /// measured would press that flat.
    #[must_use]
    pub fn limit(&self, plot: &Plot) -> Option<f64> {
        plot.limit
            .filter(|limit| (self.least..=self.most).contains(limit))
    }
}

/// A round step so that `lines` of them reach over `span`.
fn round_step(span: f64, lines: f64, scale: Scale) -> f64 {
    let rough = (span / lines).max(f64::MIN_POSITIVE);
    let ten = 10_f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|step| step * ten)
        .find(|step| *step >= rough * 0.999_999)
        .unwrap_or(10.0 * ten);
    match scale {
        // There is no half of a game.
        Scale::Count | Scale::Points | Scale::Bytes => step.ceil().max(1.0),
        _ => step,
    }
}

/// The axis over `plot`'s values: from nothing up for counts and amounts; for a
/// rating, which is never near nothing, from a little below the least.
#[must_use]
pub fn axis(plot: &Plot) -> Axis {
    let mut least = f64::INFINITY;
    let mut most = f64::NEG_INFINITY;
    let mut see = |value: f64| {
        if value.is_finite() {
            least = least.min(value);
            most = most.max(value);
        }
    };
    if plot.shape == Shape::Bars {
        for at in 0..plot.places.len() {
            let sum: f64 = plot
                .series
                .iter()
                .filter_map(|series| series.values.get(at).copied().flatten())
                .sum();
            see(sum);
        }
    } else {
        plot.series
            .iter()
            .chain(&plot.before)
            .flat_map(|series| series.values.iter().flatten())
            .for_each(|value| see(*value));
    }
    if !most.is_finite() {
        (least, most) = (0.0, 0.0);
    }
    if plot.scale != Scale::Points || plot.shape != Shape::Lines {
        least = least.min(0.0);
        most = most.max(0.0);
    }
    if (most - least).abs() < f64::EPSILON {
        most = least
            + if plot.scale == Scale::Points {
                10.0
            } else {
                1.0
            };
    }
    let step = round_step(most - least, 3.0, plot.scale);
    let first = (least / step).floor();
    let last = (most / step - 1e-9).ceil().max(first + 1.0);
    let lines = (0..=(last - first) as usize)
        .map(|n| (first + n as f64) * step)
        .collect();
    Axis {
        least: first * step,
        most: last * step,
        lines,
    }
}

/// Which of `count` places have their name on an axis `room` wide, where the
/// widest name is `name` wide: so many that no two touch, evenly far apart, the
/// first among them.
#[must_use]
pub fn named(count: usize, room: f32, name: f32) -> Vec<usize> {
    if count == 0 || room <= 0.0 {
        return Vec::new();
    }
    let each = room / count as f32;
    let step = ((name * 1.35 / each).ceil() as usize).max(1);
    (0..count).step_by(step).collect()
}

/// What `plot`'s axis is named with, `room` wide, where the widest name is
/// `name` wide: which place, and its name. Moments of a day are named at round
/// hours, whenever the values between them were measured, and places that share
/// a name, as the hours of one day do, at the first of them alone.
#[must_use]
pub fn names(plot: &Plot, room: f32, name: f32) -> Vec<(usize, String)> {
    let count = plot.places.len();
    if plot.clock.len() == count && count > 1 && room > 0.0 {
        let each = room / count as f32;
        for minutes in [5, 10, 15, 30, 60, 120, 180, 240, 360, 720] {
            let step = minutes * 60;
            let round: Vec<(usize, String)> = plot
                .clock
                .iter()
                .enumerate()
                .filter_map(|(at, clock)| {
                    let turn = clock.div_euclid(step);
                    let before = match at.checked_sub(1) {
                        Some(before) => plot.clock[before].div_euclid(step),
                        None => (clock - 1).div_euclid(step),
                    };
                    let minute = (turn * step).rem_euclid(86_400) / 60;
                    (turn != before).then(|| (at, format!("{:02}:{:02}", minute / 60, minute % 60)))
                })
                .collect();
            let fits = round
                .windows(2)
                .all(|two| (two[1].0 - two[0].0) as f32 * each >= name * 1.35);
            if fits && round.len() > 1 {
                return round;
            }
        }
    }
    let firsts = firsts(plot);
    let places = if firsts.len() == count {
        named(count, room, name)
    } else {
        let each = room.max(0.0) / count.max(1) as f32;
        // What is left of a first day has no room of its own.
        let short = firsts.len() > 2 && firsts[1] - firsts[0] < firsts[2] - firsts[1];
        let whole = &firsts[usize::from(short)..];
        (1..=whole.len())
            .map(|step| whole.iter().copied().step_by(step).collect::<Vec<_>>())
            .find(|named| {
                named
                    .windows(2)
                    .all(|two| (two[1] - two[0]) as f32 * each >= name * 1.35)
            })
            .unwrap_or_default()
    };
    places
        .into_iter()
        .map(|at| (at, plot.places[at].1.clone()))
        .collect()
}

/// The places whose name on the axis is not that of the one before.
fn firsts(plot: &Plot) -> Vec<usize> {
    let name = |at: usize| &plot.places[at].1;
    (0..plot.places.len())
        .filter(|at| {
            at.checked_sub(1)
                .is_none_or(|before| name(before) != name(*at))
        })
        .collect()
}

/// How many columns `count` tiles stand in where at most `most` fit: as many as
/// fill every row, and where no number does, the one that leaves the fewest
/// gaps.
#[must_use]
pub fn tile_columns(count: usize, most: usize) -> usize {
    let most = most.clamp(1, count.max(1));
    (most.div_ceil(2)..=most)
        .rev()
        .min_by_key(|columns| {
            let gaps = (columns - count % columns) % columns;
            // A gap is worse than one more row.
            (gaps, count.div_ceil(*columns))
        })
        .unwrap_or(most)
}

/// How `count` tiles share rows of at most `most` without a hole: into how many
/// equal parts a row is cut, and how many of them each tile takes. The last
/// row's tiles share it evenly where they are fewer, so that an odd number
/// stands two in a row where two fit, and not one below the other.
#[must_use]
pub fn tile_spans(count: usize, most: usize) -> (usize, Vec<usize>) {
    let columns = tile_columns(count, most).max(most.min(count).min(2));
    let left = count % columns;
    if left == 0 {
        return (columns, vec![1; count]);
    }
    let mut parts = columns;
    while !parts.is_multiple_of(left) {
        parts += columns;
    }
    let spans = (0..count)
        .map(|at| parts / if at < count - left { columns } else { left })
        .collect();
    (parts, spans)
}

#[cfg(test)]
mod tests {
    use super::super::sheet::Series;
    use super::*;

    fn plot(shape: Shape, scale: Scale, series: &[&[f64]]) -> Plot {
        Plot {
            id: "test",
            title: String::new(),
            note: None,
            shape,
            scale,
            places: vec![(String::new(), String::new()); series.first().map_or(0, |s| s.len())],
            along: String::new(),
            series: series
                .iter()
                .map(|values| Series {
                    name: String::new(),
                    hue: super::super::sheet::Hue::One,
                    values: values.iter().copied().map(Some).collect(),
                })
                .collect(),
            ..Plot::default()
        }
    }

    #[test]
    fn an_axis_goes_in_round_steps_over_the_highest_value() {
        let axis_of = |scale, values: &[f64]| axis(&plot(Shape::Lines, scale, &[values]));
        assert_eq!(
            axis_of(Scale::Count, &[3.0, 71.0]).lines,
            [0.0, 25.0, 50.0, 75.0]
        );
        assert_eq!(axis_of(Scale::Count, &[1.0, 0.0]).lines, [0.0, 1.0]);
        assert_eq!(axis_of(Scale::Count, &[0.0, 0.0]).lines, [0.0, 1.0]);
        assert_eq!(axis_of(Scale::Count, &[2.0]).lines, [0.0, 1.0, 2.0]);
        let elo = axis_of(Scale::Points, &[1552.0, 1571.0]);
        assert_eq!((elo.least, elo.most), (1550.0, 1580.0));
        // Sizes are said in decimal units, so that is what their steps are in.
        let memory = axis_of(Scale::Bytes, &[9.1e9]);
        assert_eq!(memory.lines, [0.0, 5e9, 10e9]);
        let one = axis_of(Scale::Points, &[1500.0]);
        assert!(one.most > one.least);
        assert!((axis_of(Scale::Count, &[0.0, 60.0]).share(30.0) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn stacked_bars_count_together() {
        let bars = plot(Shape::Bars, Scale::Count, &[&[10.0, 2.0], &[15.0, 1.0]]);
        assert_eq!(axis(&bars).most, 30.0);
        let beside = plot(Shape::Beside, Scale::Count, &[&[10.0, 2.0], &[15.0, 1.0]]);
        assert_eq!(axis(&beside).most, 15.0);
        let fell = plot(Shape::Beside, Scale::Points, &[&[-12.0, 40.0]]);
        assert_eq!(axis(&fell).lines, [-20.0, 0.0, 20.0, 40.0]);
    }

    #[test]
    fn names_on_an_axis_never_touch() {
        for (count, room, name) in [(30, 900.0, 40.0), (365, 500.0, 48.0), (24, 200.0, 30.0)] {
            let named = named(count, room, name);
            let each = room / count as f32;
            assert_eq!(named[0], 0);
            for pair in named.windows(2) {
                assert!((pair[1] - pair[0]) as f32 * each > name);
            }
        }
        assert_eq!(named(7, 700.0, 40.0).len(), 7);
        assert!(named(0, 700.0, 40.0).is_empty());
    }

    /// Quarters of an hour from half past seven on: the names are at full
    /// hours, as many as there is room for, and over midnight.
    #[test]
    fn moments_of_a_day_are_named_at_round_hours() {
        let mut day = plot(Shape::Lines, Scale::Share, &[&[0.5; 96]]);
        day.clock = (0..96)
            .map(|at| (19 * 3600 + 30 * 60 + at * 900) % 86_400)
            .collect();
        let named = |room: f32| names(&day, room, 40.0);
        let wide = named(1200.0);
        assert_eq!(wide[0], (2, "20:00".to_owned()));
        assert_eq!(wide[1], (10, "22:00".to_owned()));
        for room in [300.0, 550.0, 1200.0, 4000.0] {
            let named = named(room);
            assert!(named.len() > 1, "{room}: {named:?}");
            assert!(named.iter().any(|(_, name)| name == "00:00"), "{room}");
            for two in named.windows(2) {
                let apart = (two[1].0 - two[0].0) as f32 * room / 96.0;
                assert!(apart >= 40.0, "{room}: {two:?}");
            }
        }
        // Measured a little after the hour, it is named for the hour.
        day.clock = (0..96).map(|at| (70 + at * 900) % 86_400).collect();
        assert!(
            names(&day, 550.0, 40.0)
                .iter()
                .all(|(_, name)| name.ends_with(":00"))
        );
        // Without a clock the places have their own names.
        day.clock.clear();
        assert_eq!(names(&day, 550.0, 40.0)[0], (0, day.places[0].1.clone()));
    }

    /// A week in steps of six hours, from an afternoon on.
    #[test]
    fn a_day_is_named_once_and_where_it_begins() {
        let mut week = plot(Shape::Bars, Scale::Count, &[&[1.0; 30]]);
        for (at, place) in week.places.iter_mut().enumerate() {
            place.1 = format!("{} Dec", 18 + (at + 2) / 4);
        }
        let wide = names(&week, 1200.0, 50.0);
        assert_eq!(wide[0], (2, "19 Dec".to_owned()));
        assert_eq!(wide[1], (6, "20 Dec".to_owned()));
        assert_eq!(wide.len(), 7);
        for room in [200.0, 300.0, 500.0] {
            let some = names(&week, room, 50.0);
            assert!(some.len() > 1, "{room}: {some:?}");
            for two in some.windows(2) {
                assert_ne!(two[0].1, two[1].1);
                let apart = (two[1].0 - two[0].0) as f32 * room / 30.0;
                assert!(apart >= 50.0, "{room}: {two:?}");
            }
        }
    }

    #[test]
    fn no_row_of_tiles_has_a_hole() {
        assert_eq!(tile_spans(4, 4), (4, vec![1; 4]));
        assert_eq!(tile_spans(5, 3), (6, vec![2, 2, 2, 3, 3]));
        assert_eq!(tile_spans(11, 4), (12, [vec![3; 8], vec![4; 3]].concat()));
        assert_eq!(tile_spans(9, 2), (2, [vec![1; 8], vec![2]].concat()));
        assert_eq!(tile_spans(3, 1), (1, vec![1; 3]));
        for count in 1..20 {
            for most in 1..9 {
                let (parts, spans) = tile_spans(count, most);
                assert_eq!(spans.len(), count);
                let mut row = 0;
                for span in spans {
                    row += span;
                    assert!(row <= parts, "{count} of {most}");
                    row %= parts;
                }
                assert_eq!(row, 0, "{count} of {most}");
            }
        }
    }

    #[test]
    fn tiles_fill_their_rows() {
        assert_eq!(tile_columns(6, 6), 6);
        assert_eq!(tile_columns(6, 5), 3);
        assert_eq!(tile_columns(8, 6), 4);
        assert_eq!(tile_columns(4, 3), 2);
        assert_eq!(tile_columns(5, 6), 5);
        assert_eq!(tile_columns(5, 4), 3);
        assert_eq!(tile_columns(1, 6), 1);
        assert_eq!(tile_columns(0, 6), 1);
        for count in 1..20 {
            for most in 1..8 {
                assert!((1..=most.min(count)).contains(&tile_columns(count, most)));
            }
        }
    }
}
