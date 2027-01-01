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
}

const PLAYING: usize = 8;
const VISIBLE: usize = 40;
const DECODING: usize = 3;

/// The first picture comes alone and at once. The loop takes its place when
/// all of it is decoded, and leaves the first picture when it must rest.
#[derive(Default)]
struct Clip {
    frames: Vec<Handle<Image>>,
    work: Option<Work>,
    failed: bool,
    looped: bool,
    started: f64,
}

struct Work {
    task: Task<Option<Vec<Image>>>,
    stop: Arc<AtomicBool>,
    motion: bool,
}

impl Drop for Work {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Clip {
    fn start(&mut self, id: u32, motion: bool) {
        let stop = Arc::new(AtomicBool::new(false));
        let end = stop.clone();
        let task = IoTaskPool::get_or_init(TaskPool::new)
            .spawn(async move { media::sticker_frames(id, motion, &end).await });
        self.work = Some(Work { task, stop, motion });
    }

    fn poll(&mut self, images: &mut Assets<Image>, now: f64) {
        let Some(work) = self.work.as_mut() else {
            return;
        };
        let Some(result) = block_on(poll_once(&mut work.task)) else {
            return;
        };
        let motion = work.motion;
        self.work = None;
        // A loop that cannot be read leaves the picture that could.
        self.looped |= motion;
        if let Some(frames) = result.filter(|f| !f.is_empty()) {
            self.started = now;
            self.frames = frames.into_iter().map(|img| images.add(img)).collect();
        } else {
            self.failed |= !motion;
        }
    }

    fn rest(&mut self) {
        if self.work.as_ref().is_some_and(|w| w.motion) {
            self.work = None;
        }
        self.looped = false;
        self.frames.truncate(1);
    }

    fn bare(&self) -> bool {
        self.frames.is_empty() && !self.failed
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
    clips: BTreeMap<u32, Clip>,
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
            && approved.is_some()
            && visible.len() < VISIBLE
            && in_view(rect, clip.and_then(crate::shellkit::clip_bounds));
        if !include {
            if image.color != Color::NONE {
                image.color = Color::NONE;
                image.image = default();
            }
            continue;
        }
        let key = p.id;
        used.insert(key);
        let moving = allow(motion, approved.is_some_and(|s| s.frames > 1), &mut budget);
        if moving {
            loops.insert(key);
        }
        visible.push((entity, key, moving));
    }
    active.clips.retain(|key, _| used.contains(key));
    for (key, clip) in &mut active.clips {
        if !loops.contains(key) {
            clip.rest();
        }
    }
    let now = time.elapsed_secs_f64();
    let clips = &mut active.clips;
    for &key in &used {
        clips.entry(key).or_default().poll(&mut images, now);
    }
    let mut free = DECODING.saturating_sub(clips.values().filter(|c| c.work.is_some()).count());
    let bare = clips.values().any(Clip::bare);
    for &(_, key, _) in &visible {
        let Some(clip) = clips.get_mut(&key).filter(|c| free > 0 && c.work.is_none()) else {
            continue;
        };
        if clip.bare() {
            clip.start(key, false);
            free -= 1;
        } else if !bare && !clip.failed && !clip.looped && loops.contains(&key) {
            clip.start(key, true);
            free -= 1;
        }
    }
    for (entity, key, moving) in visible {
        if let Some(frame) = clips.get(&key).and_then(|c| c.frame(now, moving))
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

    #[test]
    fn a_loop_at_rest_keeps_its_first_picture() {
        let mut images = Assets::<Image>::default();
        let mut clip = Clip::default();
        assert!(clip.bare());
        clip.frames = (0..3).map(|_| images.add(Image::default())).collect();
        clip.looped = true;
        assert_eq!(clip.frame(1. / 24. + 0.001, true), clip.frames.get(1));
        clip.rest();
        assert_eq!((clip.frames.len(), clip.looped), (1, false));
        assert_eq!(clip.frame(9., true), clip.frames.first());
        // One that cannot be read is not asked for again and again.
        let broken = Clip {
            failed: true,
            ..Clip::default()
        };
        assert!(!broken.bare());
    }
}
