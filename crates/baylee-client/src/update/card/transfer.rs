//! Live parts of the updater. Progress changes a transform between readings,
//! never layout or the lifetime of a button. A retry remains visible even
//! while no new byte arrives from the worker.

use super::{Progress, ProgressFill, Retrying, UpdateNotice, look, stats_text};
use crate::{prefs::Prefs, settings::ClientSettings};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;
use std::time::Duration;

#[derive(Default)]
pub(in crate::update) struct Countdown {
    retry: Option<Retrying>,
    started: Duration,
    remaining: u64,
}

impl Countdown {
    pub(super) fn tick(&mut self, next: Option<&Retrying>, now: Duration) -> bool {
        let changed = self.retry.as_ref() != next;
        if changed {
            self.retry = next.cloned();
            self.started = now;
        }
        let elapsed = now.saturating_sub(self.started).as_secs();
        let seconds = next.map_or(0, |retry| retry.wait_secs.saturating_sub(elapsed));
        let redraw = changed || seconds != self.remaining;
        self.remaining = seconds;
        redraw
    }

    pub(super) fn text(&self, progress: Option<&Progress>, lang: Lang) -> String {
        let Some(retry) = &self.retry else {
            return stats_text(progress, None, lang);
        };
        if self.remaining == 0 {
            return Phrase::UpdateRetryNow
                .fill(lang, &[&retry.attempt.to_string(), &retry.of.to_string()]);
        }
        super::words::retry_in(lang, retry, self.remaining)
    }
}

/// One fill, interpolated from the last visible value. Retargeting early
/// therefore never jumps to a reading the user has not seen yet.
#[derive(Default)]
pub(in crate::update) struct Fill {
    entity: Option<Entity>,
    start: f32,
    visible: f32,
    target: f32,
    phase: f32,
}

impl Fill {
    fn advance(&mut self, entity: Entity, target: f32, delta: f32, still: bool) -> UiTransform {
        let fresh = self.entity != Some(entity);
        if fresh || (target - self.target).abs() > f32::EPSILON {
            self.entity = Some(entity);
            self.start = self.visible;
            self.target = target;
            self.phase = 0.0;
        }
        self.phase = crate::hud::motion::step(
            self.phase,
            0.2,
            delta,
            fresh || still || target <= self.visible || target >= 100.0,
        );
        if self.phase >= 1.0 {
            self.visible = target;
            return UiTransform::IDENTITY;
        }
        self.visible = self.start + (target - self.start) * self.phase;
        let ratio = (self.visible / target).clamp(0.001, 1.0);
        // Bevy scales about the centre. Keep the left edge fixed.
        UiTransform {
            scale: Vec2::new(ratio, 1.0),
            translation: Val2::percent((ratio - 1.0) * 50.0, 0.0),
            ..default()
        }
    }
}

pub(in crate::update) fn animate(
    time: Option<Res<Time<Real>>>,
    prefs: Option<Res<Prefs>>,
    mut last: Local<Fill>,
    mut fills: Query<(Entity, &Node, &mut UiTransform), With<ProgressFill>>,
) {
    let Ok((entity, node, mut transform)) = fills.single_mut() else {
        return;
    };
    let Val::Percent(width) = node.width else {
        return;
    };
    let delta = time.map_or(1.0, |t| t.delta_secs());
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    transform.set_if_neq(last.advance(entity, width, delta, still));
}

#[derive(Component)]
pub(in crate::update) struct DetailTransfer;

/// The fold can already be open when the first speed sample arrives.
pub(in crate::update) fn refresh_details(
    notice: Res<UpdateNotice>,
    settings: Option<Res<ClientSettings>>,
    mut details: Query<(&mut Text, &mut Node), With<DetailTransfer>>,
) {
    let Ok((mut text, mut node)) = details.single_mut() else {
        return;
    };
    if !notice.is_changed() && !text.is_added() {
        return;
    }
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let line = look::transfer_details(notice.reading(), lang);
    let display = if line.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if node.display != display {
        node.display = display;
    }
    if text.0 != line {
        text.0 = line;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filling_can_be_retargeted_or_stopped_without_overshooting() {
        let mut fill = Fill::default();
        let card = Entity::PLACEHOLDER;
        assert_eq!(fill.advance(card, 30., 0., false), UiTransform::IDENTITY);
        let first = fill.advance(card, 70., 0.05, false);
        assert!(first.scale.x > 30. / 70. && first.scale.x < 1.);
        let visible = fill.visible;
        let next = fill.advance(card, 75., 0., false);
        assert!((next.scale.x * 75. - visible).abs() < 0.001);
        assert_eq!(fill.advance(card, 75., 0., true), UiTransform::IDENTITY);
        assert_eq!(fill.advance(card, 0., 0., false), UiTransform::IDENTITY);
        assert_eq!(fill.advance(card, 100., 0., false), UiTransform::IDENTITY);
    }

    #[test]
    fn retries_count_down_once_per_second_then_wait_for_actual_progress() {
        let mut clock = Countdown::default();
        let retry = Retrying {
            attempt: 2,
            of: 6,
            wait_secs: 2,
            why: "HTTP 503".into(),
            at: 90,
        };
        assert!(clock.tick(Some(&retry), Duration::ZERO));
        assert!(!clock.tick(Some(&retry), Duration::from_millis(950)));
        assert!(clock.tick(Some(&retry), Duration::from_secs(1)));
        assert!(clock.text(None, Lang::En).contains("in 1 s"));
        assert!(clock.tick(Some(&retry), Duration::from_secs(2)));
        assert!(clock.text(None, Lang::En).contains("Reconnecting"));
        assert!(!clock.tick(Some(&retry), Duration::from_secs(3)));
        assert!(clock.tick(None, Duration::from_secs(4)));
        assert!(clock.text(None, Lang::En).is_empty());
    }
}
