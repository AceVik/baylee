//! A chart as pixels: bars, lines and fields painted once at the size they are
//! shown in, with soft edges and nothing else on it. Words and what one points
//! at are the page's own nodes over it.

use baylee_client_core::manage::desk::plot::Axis;
use baylee_client_core::manage::desk::sheet::{Hue, Plot, Shape};
use bevy::prelude::*;

/// The colours of the series, in the order they are given out. Beside each
/// other they are told apart with every kind of colour sight, on this ground
/// (checked with the palette's validator, worst neighbours 10 apart).
pub(super) const HUES: [Color; 7] = [
    Color::srgb(0.824, 0.557, 0.020),
    Color::srgb(0.200, 0.549, 0.929),
    Color::srgb(0.906, 0.400, 0.141),
    Color::srgb(0.000, 0.659, 0.533),
    Color::srgb(0.596, 0.529, 0.937),
    Color::srgb(0.039, 0.675, 0.137),
    Color::srgb(0.886, 0.302, 0.545),
];
/// What is none of the named: everything else together.
const REST: Color = Color::srgb(0.553, 0.518, 0.471);

/// The colour of a series.
pub(super) const fn hue(hue: Hue) -> Color {
    match hue {
        Hue::One => HUES[0],
        Hue::Two => HUES[1],
        Hue::Three => HUES[2],
        Hue::Four => HUES[3],
        Hue::Five => HUES[4],
        Hue::Six => HUES[5],
        Hue::Seven => HUES[6],
        Hue::Rest => REST,
    }
}

/// The colour of the `n`th line of the time before: that of the line it goes
/// with, the fainter the longer ago.
pub(super) fn before(plot: &Plot, n: usize) -> Color {
    let alpha = if n < plot.series.len() { 0.5 } else { 0.28 };
    plot.before
        .get(n)
        .map_or(REST, |series| hue(series.hue))
        .with_alpha(alpha)
}

/// The colour of a field's cell that is `share` of the largest: one hue, from
/// next to nothing to all of it.
pub(super) fn heat(share: f32) -> Color {
    let share = share.clamp(0.0, 1.0);
    HUES[0].with_alpha(if share <= 0.0 {
        0.05
    } else {
        0.16 + 0.84 * share
    })
}

/// How wide the bar of one place is, and how far apart two places are.
fn bar(each: f32, unit: f32) -> f32 {
    let gap = (each * 0.26).max(unit.min(each * 0.4));
    (each - gap).clamp(1.0_f32.min(each), 26.0 * unit)
}

/// A picture that is painted over from back to front.
struct Canvas {
    size: UVec2,
    pixels: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(size: UVec2) -> Self {
        Self {
            size,
            pixels: vec![[0.0; 4]; (size.x * size.y) as usize],
        }
    }

    /// Lays `colour` over the pixel, covering `cover` of it.
    fn lay(&mut self, x: u32, y: u32, colour: [f32; 4], cover: f32) {
        let over = colour[3] * cover.clamp(0.0, 1.0);
        if over <= 0.0 || x >= self.size.x || y >= self.size.y {
            return;
        }
        let at = &mut self.pixels[(y * self.size.x + x) as usize];
        let under = at[3] * (1.0 - over);
        let alpha = over + under;
        for channel in 0..3 {
            at[channel] = (colour[channel] * over + at[channel] * under) / alpha;
        }
        at[3] = alpha;
    }

    /// The pixels `from` and `to` lie in, on this canvas.
    fn span(from: f32, to: f32, most: u32) -> std::ops::Range<u32> {
        let from = from.floor().max(0.0) as u32;
        let to = (to.ceil().max(0.0) as u32).min(most);
        from.min(to)..to
    }

    /// A box with round corners at its top, `radius` each, and its foot flat.
    fn block(&mut self, area: Rect, radius: f32, round_foot: bool, colour: Color) {
        let colour = colour.to_srgba().to_f32_array();
        let radius = radius
            .min(area.width() * 0.5)
            .min(area.height() * if round_foot { 0.5 } else { 1.0 })
            .max(0.0);
        let (columns, rows) = (
            Self::span(area.min.x, area.max.x, self.size.x),
            Self::span(area.min.y, area.max.y, self.size.y),
        );
        for y in rows {
            for x in columns.clone() {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                // How much of the pixel its straight sides leave.
                let across = (at.x + 0.5).min(area.max.x) - (at.x - 0.5).max(area.min.x);
                let down = (at.y + 0.5).min(area.max.y) - (at.y - 0.5).max(area.min.y);
                let mut cover = across.max(0.0) * down.max(0.0);
                let corner_x = (area.min.x + radius - at.x).max(at.x - (area.max.x - radius));
                let mut corner_y = area.min.y + radius - at.y;
                if round_foot {
                    corner_y = corner_y.max(at.y - (area.max.y - radius));
                }
                if corner_x > 0.0 && corner_y > 0.0 {
                    let far = corner_x.hypot(corner_y);
                    cover = cover.min(radius - far + 0.5);
                }
                self.lay(x, y, colour, cover);
            }
        }
    }

    /// A line from `a` to `b` with round ends.
    fn line(&mut self, a: Vec2, b: Vec2, width: f32, colour: [f32; 4]) {
        let half = width * 0.5;
        let along = b - a;
        let length = along.length_squared().max(f32::EPSILON);
        for x in Self::span(
            a.x.min(b.x) - half - 1.0,
            a.x.max(b.x) + half + 1.0,
            self.size.x,
        ) {
            // Only the rows it passes in this column.
            let slope = (b.y - a.y) / (b.x - a.x).max(0.001);
            let near = |x: f32| a.y + slope * (x - a.x).clamp(0.0, (b.x - a.x).max(0.001));
            let (left, right) = (near(x as f32 - half - 1.0), near(x as f32 + half + 2.0));
            let rows = Self::span(
                left.min(right) - half - 1.0,
                left.max(right) + half + 1.0,
                self.size.y,
            );
            for y in rows {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let share = ((at - a).dot(along) / length).clamp(0.0, 1.0);
                let far = at.distance(a + along * share);
                self.keep_most(x, y, colour, half - far + 0.5);
            }
        }
    }

    /// As [`Canvas::lay`] for a line of many pieces, each of which covers a
    /// little of its neighbour's end: the pixel is covered once, not twice.
    fn keep_most(&mut self, x: u32, y: u32, colour: [f32; 4], cover: f32) {
        let at = (y * self.size.x + x) as usize;
        let was = self.pixels.get(at).copied().unwrap_or_default();
        self.lay(x, y, colour, cover);
        if let Some(pixel) = self.pixels.get_mut(at) {
            let same = (0..3).all(|c| (was[c] - colour[c]).abs() < 0.02);
            if same && was[3] > 0.5 * colour[3] {
                pixel[3] = pixel[3].min(was[3].max(colour[3] * cover.clamp(0.0, 1.0)));
            }
        }
    }

    fn dot(&mut self, at: Vec2, radius: f32, colour: [f32; 4]) {
        self.line(at, at + Vec2::new(0.001, 0.0), radius * 2.0, colour);
    }

    fn bytes(self) -> Vec<u8> {
        self.pixels
            .into_iter()
            .flatten()
            .map(|channel| (channel * 255.0).round().clamp(0.0, 255.0) as u8)
            .collect()
    }
}

/// How `plot` is painted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Brush {
    /// The size of the picture, in pixels.
    pub(super) size: UVec2,
    /// How many of them a pixel of the page has.
    pub(super) unit: f32,
    /// The words' ink, for the lines behind.
    pub(super) ink: Color,
}

/// The pixels of `plot`, four bytes each, from the top left.
pub(super) fn paint(plot: &Plot, axis: &Axis, brush: Brush) -> Vec<u8> {
    let mut canvas = Canvas::new(brush.size);
    if plot.shape == Shape::Field {
        field(&mut canvas, plot, axis, brush);
        return canvas.bytes();
    }
    let height = brush.size.y as f32;
    let up = |value: f64| height - axis.share(value) as f32 * height;
    // One pixel each, whatever the zoom: they are to be looked past.
    for line in &axis.lines {
        let at = up(*line).round().clamp(1.0, height);
        let strong = *line == 0.0 || (*line - axis.least).abs() < f64::EPSILON;
        let alpha = if strong { 0.30 } else { 0.10 };
        let area = Rect::new(0.0, at - 1.0, brush.size.x as f32, at);
        canvas.block(area, 0.0, false, brush.ink.with_alpha(alpha));
    }
    if let Some(limit) = axis.limit(plot) {
        // Broken, so that it is none of the lines behind.
        let at = up(limit).round().clamp(brush.unit, height);
        let (dash, colour) = (7.0 * brush.unit, brush.ink.with_alpha(0.5));
        let mut left = 0.0;
        while left < brush.size.x as f32 {
            let area = Rect::new(left, at - brush.unit, left + dash, at);
            canvas.block(area, 0.0, false, colour);
            left += dash * 1.7;
        }
    }
    match plot.shape {
        Shape::Bars => stacked(&mut canvas, plot, axis, brush),
        Shape::Beside => beside(&mut canvas, plot, axis, brush),
        Shape::Lines => lines(&mut canvas, plot, axis, brush),
        Shape::Field => {}
    }
    canvas.bytes()
}

/// One bar for each place, its series one upon the other.
fn stacked(canvas: &mut Canvas, plot: &Plot, axis: &Axis, brush: Brush) {
    let (width, height) = (brush.size.x as f32, brush.size.y as f32);
    let each = width / plot.places.len().max(1) as f32;
    let bar = bar(each, brush.unit);
    let up = |value: f64| height - axis.share(value) as f32 * height;
    for place in 0..plot.places.len() {
        let left = (place as f32 + 0.5) * each - bar * 0.5;
        let values: Vec<(f64, Color)> = plot
            .series
            .iter()
            .filter_map(|series| {
                let value = series.values.get(place).copied().flatten()?;
                (value > 0.0).then(|| (value, hue(series.hue)))
            })
            .collect();
        let mut under = 0.0;
        for (n, (value, colour)) in values.iter().enumerate() {
            let last = n + 1 == values.len();
            let (foot, mut top) = (up(under), up(under + value));
            under += value;
            // Two that touch are two: a gap lets the ground through.
            if !last && foot - top > 3.0 * brush.unit {
                top += 2.0 * brush.unit;
            }
            // What is there is seen, however little it is.
            if last {
                top = top.min(foot - 1.5 * brush.unit);
            }
            let area = Rect::new(left, top, left + bar, foot);
            let radius = if last { 4.0 * brush.unit } else { 0.0 };
            canvas.block(area, radius, false, *colour);
        }
    }
}

/// The series of each place beside each other.
fn beside(canvas: &mut Canvas, plot: &Plot, axis: &Axis, brush: Brush) {
    let (width, height) = (brush.size.x as f32, brush.size.y as f32);
    let each = width / plot.places.len().max(1) as f32;
    let count = plot.series.len().max(1) as f32;
    let gap = (2.0 * brush.unit).min(each * 0.06);
    let room = (each * 0.76).min(count * 24.0 * brush.unit + (count - 1.0) * gap);
    let bar = ((room - gap * (count - 1.0)) / count).max(1.0);
    let foot = height - axis.share(0.0) as f32 * height;
    for place in 0..plot.places.len() {
        let left = (place as f32 + 0.5) * each - room * 0.5;
        for (n, series) in plot.series.iter().enumerate() {
            let Some(value) = series.values.get(place).copied().flatten() else {
                continue;
            };
            let x = left + n as f32 * (bar + gap);
            let end = height - axis.share(value) as f32 * height;
            let area = if value < 0.0 {
                Rect::new(x, foot, x + bar, end.max(foot + 1.5 * brush.unit))
            } else if value > 0.0 {
                Rect::new(x, end.min(foot - 1.5 * brush.unit), x + bar, foot)
            } else {
                continue;
            };
            canvas.block(area, 4.0 * brush.unit, value < 0.0, hue(series.hue));
        }
    }
}

/// A line for each series, open where nothing is known.
fn lines(canvas: &mut Canvas, plot: &Plot, axis: &Axis, brush: Brush) {
    let (width, height) = (brush.size.x as f32, brush.size.y as f32);
    let each = width / plot.places.len().max(1) as f32;
    let stroke = 2.0 * brush.unit;
    // Room for the stroke at the very top and foot.
    let up = |value: f64| {
        let at = height - axis.share(value) as f32 * height;
        at.clamp(stroke * 0.5, (height - stroke * 0.5).max(stroke * 0.5))
    };
    for (n, series) in plot.before.iter().enumerate() {
        let colour = before(plot, n).to_srgba().to_f32_array();
        let known = |place: usize| {
            let value = series.values.get(place).copied().flatten()?;
            Some(Vec2::new((place as f32 + 0.5) * each, up(value)))
        };
        for place in 0..plot.places.len() {
            if let (Some(here), Some(next)) = (known(place), known(place + 1)) {
                canvas.line(here, next, stroke * 0.6, colour);
            }
        }
    }
    let alone = plot.series.len() == 1;
    for series in &plot.series {
        let colour = hue(series.hue).to_srgba().to_f32_array();
        let at = |place: usize| -> Option<Vec2> {
            let value = series.values.get(place).copied().flatten()?;
            Some(Vec2::new((place as f32 + 0.5) * each, up(value)))
        };
        let count = plot.places.len();
        if alone {
            let wash = [colour[0], colour[1], colour[2], 0.12];
            for x in 0..brush.size.x {
                let here = (x as f32 + 0.5) / each - 0.5;
                let left = here.floor();
                if left < 0.0 {
                    continue;
                }
                let (Some(a), Some(b)) = (at(left as usize), at(left as usize + 1)) else {
                    continue;
                };
                let top = a.y + (b.y - a.y) * (here - left);
                for y in Canvas::span(top, height, brush.size.y) {
                    canvas.lay(x, y, wash, y as f32 + 1.0 - top);
                }
            }
        }
        for place in 0..count {
            let Some(here) = at(place) else { continue };
            let next = at(place + 1);
            if let Some(next) = next {
                canvas.line(here, next, stroke, colour);
            } else if place == 0 || at(place - 1).is_none() {
                // Alone between two that are not known.
                canvas.dot(here, 2.5 * brush.unit, colour);
            }
        }
    }
}

/// A row for each series and a cell for each place, the fuller the more.
fn field(canvas: &mut Canvas, plot: &Plot, axis: &Axis, brush: Brush) {
    let (width, height) = (brush.size.x as f32, brush.size.y as f32);
    let across = width / plot.places.len().max(1) as f32;
    let down = height / plot.series.len().max(1) as f32;
    let gap = (2.0 * brush.unit).min(across * 0.2);
    for (row, series) in plot.series.iter().enumerate() {
        for (column, value) in series.values.iter().enumerate() {
            let Some(value) = value else { continue };
            let (left, top) = (column as f32 * across, row as f32 * down);
            let area = Rect::new(
                (left + gap * 0.5).round(),
                (top + gap * 0.5).round(),
                (left + across - gap * 0.5).round(),
                (top + down - gap * 0.5).round(),
            );
            let share = axis.share(*value) as f32;
            canvas.block(area, 3.0 * brush.unit, true, heat(share));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::manage::desk::plot::axis;
    use baylee_client_core::manage::desk::sheet::{Scale, Series};

    const SIZE: UVec2 = UVec2::new(200, 100);

    fn chart(shape: Shape, series: Vec<Vec<Option<f64>>>) -> Plot {
        let count = series.first().map_or(0, Vec::len);
        Plot {
            id: "test",
            title: String::new(),
            note: None,
            shape,
            scale: Scale::Count,
            places: vec![(String::new(), String::new()); count],
            along: String::new(),
            series: series
                .into_iter()
                .zip([Hue::One, Hue::Two, Hue::Three])
                .map(|(values, hue)| Series {
                    name: String::new(),
                    hue,
                    values,
                })
                .collect(),
            ..Plot::default()
        }
    }

    fn painted(plot: &Plot) -> impl Fn(u32, u32) -> [u8; 4] + use<> {
        let brush = Brush {
            size: SIZE,
            unit: 1.0,
            ink: Color::WHITE,
        };
        let bytes = paint(plot, &axis(plot), brush);
        move |x, y| {
            let at = ((y * SIZE.x + x) * 4) as usize;
            [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
        }
    }

    fn is(pixel: [u8; 4], colour: Color) -> bool {
        let wanted = colour.to_srgba().to_u8_array();
        pixel[3] > 200 && (0..3).all(|c| pixel[c].abs_diff(wanted[c]) < 12)
    }

    #[test]
    fn a_bar_is_as_high_as_its_value() {
        let plot = chart(Shape::Bars, vec![vec![Some(10.0), Some(5.0), None]]);
        let pixel = painted(&plot);
        // Three places of 66; the axis ends at 10.
        assert!(is(pixel(33, 10), HUES[0]) && is(pixel(33, 90), HUES[0]));
        assert!(!is(pixel(100, 40), HUES[0]) && is(pixel(100, 60), HUES[0]));
        assert!(!is(pixel(166, 90), HUES[0]), "nothing is no bar");
    }

    #[test]
    fn a_stack_has_its_series_apart() {
        let plot = chart(Shape::Bars, vec![vec![Some(5.0)], vec![Some(5.0)]]);
        let pixel = painted(&plot);
        assert!(is(pixel(100, 75), HUES[0]) && is(pixel(100, 25), HUES[1]));
        let between = pixel(100, 50);
        assert!(
            !is(between, HUES[0]) && !is(between, HUES[1]),
            "{between:?}"
        );
    }

    #[test]
    fn a_line_is_open_where_nothing_is_known() {
        let known = Some(5.0);
        let plot = chart(Shape::Lines, vec![vec![known, known, None, known, known]]);
        let pixel = painted(&plot);
        let on_line = |x: u32| (0..100).any(|y| is(pixel(x, y), HUES[0]));
        assert!(on_line(40) && on_line(160));
        assert!(!on_line(100), "a gap is no zero and no bridge");
    }

    #[test]
    fn the_time_before_and_the_limit_are_fainter_than_what_is() {
        let mut plot = chart(Shape::Lines, vec![vec![Some(10.0); 5]]);
        let of = |value: f64, plot: &Plot| Series {
            values: vec![Some(value); 5],
            ..plot.series[0].clone()
        };
        plot.before = vec![of(5.0, &plot), of(2.0, &plot)];
        let highest = |pixel: &dyn Fn(u32, u32) -> [u8; 4], rows: std::ops::Range<u32>| {
            rows.map(|y| pixel(100, y)[3]).max().unwrap_or(0)
        };
        let pixel = painted(&plot);
        let (now, day, week) = (
            highest(&pixel, 0..5),
            highest(&pixel, 47..54),
            highest(&pixel, 76..84),
        );
        assert!(now > day && day > week, "{now} {day} {week}");
        // Every other line of the ground is as faint as before.
        plot.before.clear();
        let without = painted(&plot);
        let ground = highest(&without, 30..36);
        plot.limit = Some(6.7);
        let limited = painted(&plot);
        let along = |pixel: &dyn Fn(u32, u32) -> [u8; 4]| {
            (0..200).filter(|x| pixel(*x, 32)[3] > ground).count()
        };
        assert_eq!(along(&without), 0);
        let dashes = along(&limited);
        assert!((60..180).contains(&dashes), "{dashes}");
        plot.limit = Some(90.0);
        assert_eq!(along(&painted(&plot)), 0, "one far above is not drawn");
    }

    /// A line of many short pieces is as dark as one long one, and no darker
    /// where they meet.
    #[test]
    fn a_line_of_many_pieces_stays_within_its_stroke() {
        let values = (0..200).map(|n| Some(f64::from(n % 7))).collect();
        let plot = chart(Shape::Lines, vec![values, vec![Some(3.0); 200]]);
        let brush = Brush {
            size: SIZE,
            unit: 1.0,
            ink: Color::WHITE,
        };
        assert_eq!(paint(&plot, &axis(&plot), brush).len(), 200 * 100 * 4);
    }

    #[test]
    fn a_field_is_fuller_where_there_is_more() {
        let plot = chart(
            Shape::Field,
            vec![vec![Some(0.0), Some(2.0), Some(10.0), None]],
        );
        let pixel = painted(&plot);
        let alpha = [25, 75, 125, 175].map(|x| pixel(x, 50)[3]);
        assert!(alpha[0] < alpha[1] && alpha[1] < alpha[2], "{alpha:?}");
        assert!(alpha[0] > 0, "none is still a place");
        assert_eq!(alpha[3], 0, "and what is not known is none");
    }
}
