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
}

/// A round step so that `lines` of them reach over `span`.
fn round_step(span: f64, lines: f64, scale: Scale) -> f64 {
    let rough = (span / lines).max(f64::MIN_POSITIVE);
    if scale == Scale::Bytes {
        // Whole and even steps of the unit it is said in.
        let unit = 1024_f64.powf(rough.log(1024.0).floor().max(0.0));
        let steps = [1.0, 2.0, 4.0, 5.0, 8.0, 10.0, 16.0, 20.0, 32.0, 50.0, 64.0];
        let over = [100.0, 128.0, 200.0, 256.0, 500.0, 512.0, 1024.0];
        return steps
            .iter()
            .chain(&over)
            .map(|step| step * unit)
            .find(|step| *step >= rough)
            .unwrap_or(1024.0 * unit);
    }
    let ten = 10_f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|step| step * ten)
        .find(|step| *step >= rough * 0.999_999)
        .unwrap_or(10.0 * ten);
    match scale {
        // There is no half of a game.
        Scale::Count | Scale::Points => step.ceil().max(1.0),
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
    if most - least < f64::EPSILON {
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
            opens: Vec::new(),
            as_table: false,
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
        let memory = axis_of(Scale::Bytes, &[6.2 * 1024_f64.powi(3)]);
        assert_eq!(memory.most, 8.0 * 1024_f64.powi(3));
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
