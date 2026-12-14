//! Small, local navigation index. Never look beyond the presented timeline.
use super::{BRASS, BarAsk, Lang, UiFonts, palette, round};
use crate::replay::SharedTimeline;
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Marks {
    pub(super) tape: Option<SharedTimeline>,
    stars: Arc<Vec<usize>>,
    bursts: Arc<[usize]>,
}

impl Marks {
    pub(super) fn for_tape(tape: Option<SharedTimeline>) -> Self {
        let Some(timeline) = tape.as_ref().map(|t| &t.0) else {
            return Self::default();
        };
        // One per turn, then the twelve busiest. Skip the initial snapshot.
        let mut peaks: Vec<_> = timeline
            .turns()
            .iter()
            .filter_map(|turn| {
                (turn.first.max(1)..turn.first + turn.len)
                    .filter_map(|step| {
                        let lines = timeline.step(step)?.lines;
                        (lines >= 3).then_some((std::cmp::Reverse(lines), step))
                    })
                    .min()
            })
            .collect();
        peaks.sort_unstable();
        let mut steps: Vec<_> = peaks.into_iter().take(12).map(|p| p.1).collect();
        steps.sort_unstable();
        Self {
            tape,
            bursts: steps.into(),
            ..default()
        }
    }

    pub(super) fn toggle(&mut self, step: usize) {
        if self.tape.as_ref().is_some_and(|t| step < t.0.len()) {
            toggle_sorted(Arc::make_mut(&mut self.stars), step);
        }
    }

    pub(super) fn next(&self, step: usize, ask: BarAsk) -> Option<usize> {
        let list: &[usize] = if ask == BarAsk::NextBookmark {
            &self.stars
        } else {
            &self.bursts
        };
        list.get(list.partition_point(|&i| i <= step))
            .or_else(|| list.first())
            .copied()
    }

    pub(super) fn paint(&self, commands: &mut Commands, track: Entity) {
        let Some(tape) = &self.tape else { return };
        for (marks, color, y) in [
            (&*self.bursts, Color::srgb(0.30, 0.87, 0.85), 14.0),
            (self.stars.as_slice(), BRASS, -3.0),
        ] {
            let mut last = -1.;
            for &step in marks {
                let x = tape.0.fraction_of(step);
                // Combine overlapping dots on long tapes. Seeking stays exact.
                if x - last < 0.004 {
                    continue;
                }
                last = x;
                let marker = commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(x * 100.),
                            margin: UiRect::left(px(-4)),
                            top: px(y),
                            width: px(8),
                            height: px(8),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(color),
                        BorderColor::all(palette::DOCK_GROUND),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(track).add_child(marker);
            }
        }
    }

    pub(super) fn buttons(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        middle: Entity,
    ) {
        if self.tape.is_none() {
            return;
        }
        for (glyph, hint, ask, count) in [
            ('\u{f005}', Phrase::ReplayBookmark, BarAsk::Bookmark, None),
            (
                '\u{f02e}',
                Phrase::ReplayNextBookmark,
                BarAsk::NextBookmark,
                Some(self.stars.len()),
            ),
            (
                '\u{f0e7}',
                Phrase::ReplayNextMoment,
                BarAsk::NextMoment,
                Some(self.bursts.len()),
            ),
        ] {
            let title = hint.text(lang);
            let label = count.map_or_else(|| title.to_owned(), |n| format!("{title} · {n}"));
            let button = round(commands, fonts, glyph, false, &label, ask);
            if count == Some(0) {
                commands
                    .entity(button)
                    .insert(BackgroundColor(palette::DOCK_GROUND.with_alpha(0.6)));
            }
            commands.entity(middle).add_child(button);
        }
    }
}

fn toggle_sorted(steps: &mut Vec<usize>, step: usize) {
    match steps.binary_search(&step) {
        Ok(pos) => {
            steps.remove(pos);
        }
        Err(pos) => steps.insert(pos, step),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bookmarks_wrap_and_toggle_without_moving_another_viewers_copy() {
        let mut index = Marks::default();
        assert_eq!(index.next(1, BarAsk::NextBookmark), None);
        for i in [8, 2, 7, 7] {
            toggle_sorted(Arc::make_mut(&mut index.stars), i);
        }
        let earlier = index.clone();
        toggle_sorted(Arc::make_mut(&mut index.stars), 2);
        assert_eq!(earlier.next(2, BarAsk::NextBookmark), Some(8));
        assert_eq!(earlier.next(9, BarAsk::NextBookmark), Some(2));
        assert_eq!(index.next(9, BarAsk::NextBookmark), Some(8));
        assert_eq!(index.next(1, BarAsk::NextMoment), None);
    }
}
