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
    full_width: f32,
    last_clip: f32,
}

impl ElideText {
    /// Tracks `text` for post-layout ellipsis truncation when clipped.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            full: text.into(),
            full_width: 0.0,
            last_clip: -1.0,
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
        if elide.full_width <= 0.0 && text.0 == elide.full {
            elide.full_width = laid_w;
        }
        if elide.full_width <= 0.0 {
            continue;
        }
        if laid_w <= clip_w + 0.5 && (text.0 == elide.full || clip_w <= elide.last_clip + 4.0) {
            continue;
        }
        if text.0 == "\u{2026}" && laid_w > clip_w + 0.5 {
            continue;
        }
        let want = if elide.full_width <= clip_w + 0.5 {
            elide.full.clone()
        } else if laid_w > clip_w + 0.5 && text.0 != elide.full {
            let trimmed = text.0.trim_end_matches('\u{2026}');
            let cur_chars: Vec<char> = trimmed.chars().collect();
            let avg = (laid_w / (cur_chars.len() + 1).max(1) as f32).max(1.0);
            let ratio = ((clip_w - avg * 0.6) / laid_w).clamp(0.0, 0.99);
            let next_keep = ((cur_chars.len() as f32 * ratio).floor().max(0.0) as usize)
                .min(cur_chars.len().saturating_sub(1));
            let prefix: String = cur_chars[..next_keep].iter().collect();
            let cleaned = prefix.trim_end_matches([' ', ',', ';', ':', '\u{b7}', '-', '\u{2014}']);
            format!("{cleaned}\u{2026}")
        } else {
            elide_to_fit(&elide.full, elide.full_width, clip_w)
        };
        if (elide.last_clip - clip_w).abs() > 0.5 {
            elide.last_clip = clip_w;
        }
        if text.0 != want {
            text.0 = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
