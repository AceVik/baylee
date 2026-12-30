//! One line of text that ends in `…` when its box is narrower than its words.
//!
//! A row marks its single-line [`Text`] with an [`ElideText`] inside an
//! `Overflow::clip_x()` container, and [`elide_cells`], run after layout,
//! replaces the clipped tail with a trailing `…`: a long name never shifts a
//! row's height or hard-clips mid-letter. The deck builder, the lobby's lists
//! and the table's AI badge all draw their names this way.

use bevy::prelude::*;

/// Marks a single-line [`Text`] inside an `Overflow::clip_x()` container so
/// [`elide_cells`] replaces the clipped tail with a trailing `…` whenever the
/// laid-out string overflows its clip box.
#[derive(Component, Clone, Debug)]
pub struct ElideText {
    full: String,
    last_clip: f32,
    measured: f32,
    fits: usize,
    over: usize,
    trying: Option<usize>,
}

impl ElideText {
    /// Tracks `text` for post-layout ellipsis truncation when clipped.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            full: text.into(),
            last_clip: -1.0,
            measured: 0.0,
            fits: 0,
            over: 0,
            trying: None,
        }
    }

    /// The whole words, before any `…`.
    #[must_use]
    pub fn full(&self) -> &str {
        &self.full
    }
}

/// Shortens `full` (whose full measured pixel width is `full_width`) with a
/// trailing `…` so it fits within `clip_width`.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn elide_to_fit(full: &str, full_width: f32, clip_width: f32) -> String {
    if full_width <= clip_width + 0.5 {
        return full.to_string();
    }
    let chars: Vec<char> = full.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let avg = (full_width / chars.len() as f32).max(1.0);
    let ellipsis_w = avg * 1.15;
    let target = (clip_width - ellipsis_w).max(0.0);
    let keep = ((target / full_width) * chars.len() as f32)
        .floor()
        .max(0.0) as usize;
    let keep = keep.min(chars.len().saturating_sub(1));
    let prefix: String = chars[..keep].iter().collect();
    let cleaned = prefix.trim_end_matches([' ', ',', ';', ':', '\u{b7}', '-', '\u{2014}']);
    format!("{cleaned}\u{2026}")
}

/// Replaces the clipped tail of any [`ElideText`] whose laid-out width
/// exceeds its `Overflow::clip_x()` parent box with a trailing `…`, without
/// mutating anything on quiet frames at rest.
#[allow(
    clippy::type_complexity,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn elide_cells(
    mut texts: Query<(
        &mut Text,
        &mut ElideText,
        Ref<bevy::text::TextLayoutInfo>,
        &ChildOf,
    )>,
    clips: Query<&ComputedNode>,
    ticks: bevy::ecs::system::SystemChangeTick,
) {
    for (mut text, mut elide, layout, parent) in &mut texts {
        let laid_w = layout.size.x;
        if laid_w <= 0.0 {
            continue;
        }
        // Cut since it was measured: the measure is of the longer words, and
        // by it the line would be cut again, down to its first letters.
        if text
            .last_changed()
            .is_newer_than(layout.last_changed(), ticks.this_run())
        {
            continue;
        }
        let Ok(clip) = clips.get(parent.parent()) else {
            continue;
        };
        let clip_w = clip.size().x;
        if clip_w <= 0.0 {
            continue;
        }
        let resized = (elide.last_clip - clip_w).abs() > 0.5;
        if elide.trying.is_none() && !resized && (elide.measured - laid_w).abs() <= 0.5 {
            continue;
        }
        elide.last_clip = clip_w;
        elide.measured = laid_w;
        let fits = laid_w <= clip_w + 0.5;
        if text.0 == elide.full {
            elide.trying = None;
            if fits {
                continue;
            }
            elide.fits = 0;
            elide.over = elide.full.chars().count();
            let first = elide_to_fit(&elide.full, laid_w, clip_w);
            elide.trying = Some(first.chars().count().saturating_sub(1));
            text.0 = first;
            continue;
        }
        // A different font, scale or clip needs a fresh full measurement.
        // While fitting, use the actual prefix widths to correct the estimate.
        let Some(n) = elide.trying.take().filter(|_| !resized) else {
            text.0.clone_from(&elide.full);
            continue;
        };
        if fits {
            elide.fits = n;
        } else {
            elide.over = n;
        }
        // As many letters as the line has room for, by the width of those just
        // laid out. A letter or so from the truth, so the line comes to rest
        // within a frame or two and is never seen searching.
        let room = ((n + 1) as f32 * clip_w / laid_w) as usize;
        let room = room.saturating_sub(1);
        if fits && (room <= n || elide.over <= n + 1) {
            continue;
        }
        let next = if elide.over <= elide.fits + 1 {
            elide.fits
        } else {
            room.clamp(elide.fits + 1, elide.over - 1)
        };
        elide.trying = Some(next);
        let prefix: String = elide.full.chars().take(next).collect();
        let cleaned = prefix.trim_end_matches([' ', ',', ';', ':', '\u{b7}', '-', '\u{2014}']);
        let want = format!("{cleaned}…");
        if text.0 != want {
            text.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real letters differ in width; the line may still not be seen hunting
    /// for its length: from the first cut it moves by a few letters at most.
    #[test]
    fn a_cut_line_comes_to_rest_without_searching() {
        let width = |c: char| match c {
            'i' | 'l' | 'j' | 't' | '-' => 4.0_f32,
            'm' | 'w' | 'M' | 'G' => 15.0,
            '\u{2026}' => 10.0,
            _ => 9.0,
        };
        let full = "Glutklauen-Räuber, immer im Winter wieder";
        let mut app = App::new();
        app.add_systems(Update, elide_cells);
        let clip = app
            .world_mut()
            .spawn(ComputedNode {
                size: Vec2::new(150., 20.),
                ..default()
            })
            .id();
        let label = app
            .world_mut()
            .spawn((Text::new(full), ElideText::new(full), ChildOf(clip)))
            .id();
        let mut seen = Vec::new();
        for _ in 0..8 {
            let text = app.world().get::<Text>(label).unwrap().0.clone();
            let laid = text.chars().map(width).sum::<f32>();
            seen.push((text.chars().count(), laid));
            app.world_mut()
                .get_mut::<bevy::text::TextLayoutInfo>(label)
                .unwrap()
                .size
                .x = laid;
            app.update();
        }
        let (last, laid) = *seen.last().unwrap();
        assert!(laid <= 150.5 && laid > 130., "{seen:?}");
        assert!(seen[3..].iter().all(|(n, _)| *n == last), "{seen:?}");
        assert!(
            seen[1..].iter().all(|(n, _)| n.abs_diff(last) <= 4),
            "{seen:?}"
        );
    }

    #[test]
    fn a_new_measurement_replaces_the_old_full_width() {
        let mut app = App::new();
        app.add_systems(Update, elide_cells);
        let clip = app
            .world_mut()
            .spawn(ComputedNode {
                size: Vec2::new(120., 20.),
                ..default()
            })
            .id();
        let full = "abcdefghij";
        let label = app
            .world_mut()
            .spawn((Text::new(full), ElideText::new(full), ChildOf(clip)))
            .id();
        let measure = |app: &mut App, width| {
            app.world_mut()
                .get_mut::<bevy::text::TextLayoutInfo>(label)
                .unwrap()
                .size
                .x = width;
            app.update();
            app.world().get::<Text>(label).unwrap().0.clone()
        };
        assert_eq!(measure(&mut app, 100.), full);
        assert_ne!(measure(&mut app, 200.), full);
        for _ in 0..5 {
            let count = app.world().get::<Text>(label).unwrap().0.chars().count();
            measure(&mut app, f32::from(u16::try_from(count).unwrap()) * 20.);
        }
        // The font gets smaller again while only the shortened label is visible.
        measure(&mut app, 50.);
        assert_eq!(measure(&mut app, 100.), full);
    }

    #[test]
    fn elide_to_fit_keeps_fitting_text_and_ends_overflow_with_ellipsis() {
        assert_eq!(
            elide_to_fit("Lightning Bolt", 100.0, 120.0),
            "Lightning Bolt"
        );
        assert_eq!(
            elide_to_fit("Lightning Bolt", 100.0, 100.0),
            "Lightning Bolt"
        );
        let cut = elide_to_fit("70,000 Light-Years from Home", 220.0, 110.0);
        assert!(cut.ends_with('\u{2026}'), "expected ellipsis: {cut}");
        assert!(cut.chars().count() < "70,000 Light-Years from Home".chars().count());
        assert!(
            !cut.ends_with(" \u{2026}"),
            "no trailing space before ellipsis: {cut}"
        );
    }
}
