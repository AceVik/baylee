//! A visible placement gets a poster. Only eight placements may advance,
//! even if several show the same sticker. Drop pending work on close.
use super::{ChatUi, media};
use bevy::{
    prelude::*,
    tasks::{IoTaskPool, Task, TaskPool, block_on, futures_lite::future::poll_once},
    ui::{CalculatedClip, UiGlobalTransform},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Component)]
pub(in crate::social::attach) struct Place {
    pub id: u32,
    pub sample: bool,
}

const PLAYING: usize = 8;
const VISIBLE: usize = 40;

struct Clip {
    frames: Vec<Handle<Image>>,
    task: Option<Task<Option<Vec<Image>>>>,
    stop: Arc<AtomicBool>,
    motion: bool,
    started: f64,
}

impl Drop for Clip {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Clip {
    fn new(id: u32, motion: bool, sample: bool) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let end = stop.clone();
        let task = IoTaskPool::get_or_init(TaskPool::new).spawn(async move {
            if sample {
                #[cfg(feature = "dev-control")]
                return super::samples::draw(id, motion);
                #[cfg(not(feature = "dev-control"))]
                return None;
            }
            media::sticker_frames(id, motion, &end).await
        });
        Self {
            frames: Vec::new(),
            task: Some(task),
            stop,
            motion,
            started: 0.,
        }
    }

    fn poll(&mut self, images: &mut Assets<Image>, now: f64) {
        if let Some(task) = self.task.as_mut()
            && let Some(result) = block_on(poll_once(task))
        {
            self.task = None;
            self.started = now;
            self.frames = result
                .unwrap_or_default()
                .into_iter()
                .map(|img| images.add(img))
                .collect();
        }
    }

    fn frame(&self, now: f64, playing: bool) -> Option<&Handle<Image>> {
        let n = self.frames.len();
        if !playing || n <= 1 {
            return self.frames.first();
        }
        let elapsed = std::time::Duration::try_from_secs_f64(now - self.started).ok()?;
        let i = elapsed.as_nanos() * 24 / 1_000_000_000;
        self.frames
            .get(usize::try_from(i % u128::try_from(n).ok()?).ok()?)
    }
}

#[derive(Default)]
pub(in crate::social::attach) struct Running {
    revision: u64,
    clips: BTreeMap<(u32, bool), Clip>,
}

fn in_view(rect: Rect, clip: Option<Rect>) -> bool {
    rect.width() > 0.
        && rect.height() > 0.
        && clip.is_none_or(|visible| !rect.intersect(visible).is_empty())
}

fn allow(motion: bool, animated: bool, budget: &mut usize) -> bool {
    if !motion || !animated || *budget == 0 {
        return false;
    }
    *budget -= 1;
    true
}

#[allow(clippy::type_complexity)] // The final clip, size and visibility all matter for a scrolling list.
pub(in crate::social::attach) fn animate(
    ui: Res<ChatUi>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut pictures: Query<(
        Entity,
        &Place,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&CalculatedClip>,
        &InheritedVisibility,
        &mut ImageNode,
    )>,
    images: Option<ResMut<Assets<Image>>>,
    time: Res<Time<Real>>,
    mut active: Local<Running>,
) {
    if !ui.shown() || pictures.is_empty() {
        if !active.clips.is_empty() {
            active.clips.clear();
        }
        return;
    }
    let Some(mut images) = images else {
        return;
    };
    if active.revision != media::revision() {
        active.clips.clear();
        active.revision = media::revision();
    }
    let motion = !prefs.is_some_and(|p| p.all().reduce_motion);
    let mut budget = PLAYING;
    let mut visible = Vec::new();
    let mut used = BTreeSet::new();
    let mut loops = BTreeSet::new();
    for (entity, p, node, at, clip, shown, mut image) in &mut pictures {
        let rect = Rect::from_center_size(at.translation, node.size());
        let approved = media::sticker(p.id);
        let include = shown.get()
            && (p.sample || approved.is_some())
            && visible.len() < VISIBLE
            && in_view(rect, clip.and_then(crate::shellkit::clip_bounds));
        if !include {
            if image.color != Color::NONE {
                image.color = Color::NONE;
                image.image = default();
            }
            continue;
        }
        let key = (p.id, p.sample);
        used.insert(key);
        let moving = allow(
            motion,
            p.sample || approved.is_some_and(|s| s.frames > 1),
            &mut budget,
        );
        if moving {
            loops.insert(key);
        }
        visible.push((entity, key, moving));
    }
    active
        .clips
        .retain(|key, clip| used.contains(key) && clip.motion == loops.contains(key));
    let now = time.elapsed_secs_f64();
    let mut pending = active
        .clips
        .values()
        .filter(|clip| clip.task.is_some())
        .count();
    for (entity, key, moving) in visible {
        if !active.clips.contains_key(&key) && pending < 3 {
            active
                .clips
                .insert(key, Clip::new(key.0, loops.contains(&key), key.1));
            pending += 1;
        }
        let Some(clip) = active.clips.get_mut(&key) else {
            continue;
        };
        clip.poll(&mut images, now);
        if let Some(frame) = clip.frame(now, moving)
            && let Ok((.., mut image)) = pictures.get_mut(entity)
            && (&image.image != frame || image.color == Color::NONE)
        {
            image.image = frame.clone();
            image.color = Color::WHITE;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_eight_placements_move_and_none_under_reduced_motion() {
        let mut budget = PLAYING;
        assert!(!allow(false, true, &mut budget));
        assert!(!allow(true, false, &mut budget));
        assert_eq!(
            (0..32).filter(|_| allow(true, true, &mut budget)).count(),
            8
        );
        let clip = Rect::new(0., 0., 100., 100.);
        assert!(!in_view(Rect::new(0., 102., 50., 140.), Some(clip)));
        assert!(in_view(Rect::new(0., 99., 50., 140.), Some(clip)));
        assert!(!in_view(Rect::default(), None));
    }
}
