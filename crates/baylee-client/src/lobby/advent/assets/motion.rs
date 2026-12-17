//! One decoder and one texture per distinct visible cosmetic. The worker
//! supplies at most one frame ahead. The renderer never waits for a frame.
#[cfg(test)]
mod tests;

use super::{AssetMeta, Book};
use crate::{
    cosmetic_frames::{Frame, Stream},
    event_cosmetics::{CosmeticPreview, Worn},
    quality,
};
use baylee_avif::Bounds;
use bevy::{
    prelude::*,
    render::render_resource::TextureFormat,
    ui::CalculatedClip,
    window::{AppLifecycle, PrimaryWindow},
};
use std::{
    cmp::Reverse,
    sync::{Arc, mpsc::TryRecvError},
    time::Duration,
};

const SOURCE_BYTES: usize = 64 * 1024 * 1024;
const MAX_SOURCES: usize = 24;
// Allow a distinct sleeve and mat for each of the eight seats. Keep the
// per-render upload budget independent of how many tracks are playing.
const MAX_STREAMS: usize = 16;
const RESIDENT_PIXELS: u32 = 17_000_000;
// Move one slot at a time when a page exceeds the concurrent decoder budget.
const QUANTUM: Duration = Duration::from_secs(2);
// Four 1800 x 720 mats fit. Larger images compete for the same upload budget.
const FRAME_PIXELS: u32 = 5_200_000;
const LAUNCH_INTERVAL: Duration = Duration::from_millis(70);
const MIN_FRAME: Duration = Duration::from_micros(33_333);

pub(super) fn carrier(bytes: &[u8], meta: AssetMeta) -> Option<Arc<[u8]>> {
    let bounds = &Bounds::COSMETIC;
    let (w, h) = (u32::from(meta.width), u32::from(meta.height));
    if !bounds.contains_frame(w, h) {
        return None;
    }
    baylee_avif::cosmetic_loop(bytes)?;
    Some(Arc::from(bytes))
}

struct Clip {
    id: AssetId<Image>,
    meta: AssetMeta,
    webp: Arc<[u8]>,
    owned: bool,
}

impl Clip {
    fn pixels(&self) -> u32 {
        u32::from(self.meta.width) * u32::from(self.meta.height)
    }
}

/// Weak image IDs let the inventory's visible page outlive its four-entry
/// texture cache without retaining any discarded texture here.
#[derive(Default)]
pub(super) struct Clips(Vec<Clip>);

impl Clips {
    pub(super) fn add(
        &mut self,
        id: AssetId<Image>,
        meta: AssetMeta,
        webp: Arc<[u8]>,
        owned: bool,
    ) {
        if let Some(clip) = self.0.iter_mut().find(|clip| clip.id == id) {
            clip.owned |= owned;
            return;
        }
        if webp.len() > SOURCE_BYTES {
            return;
        }
        let mut bytes = webp.len() + self.0.iter().map(|c| c.webp.len()).sum::<usize>();
        while bytes > SOURCE_BYTES || self.0.len() >= MAX_SOURCES {
            bytes -= self.0.remove(0).webp.len();
        }
        self.0.push(Clip {
            id,
            meta,
            webp,
            owned,
        });
    }

    pub(super) fn pinned(
        &self,
        images: &mut Assets<Image>,
        meta: &AssetMeta,
    ) -> Option<Handle<Image>> {
        let clip = self
            .0
            .iter()
            .find(|c| c.owned && c.meta.digest == meta.digest)?;
        images.get_strong_handle(clip.id)
    }

    pub(super) fn prune(&mut self, images: &Assets<Image>, ready: &super::VecDeque<super::Ready>) {
        // A table material can outlive a just-revoked slot by a frame.
        // Only the account's inventory may still pin it in that case.
        self.0.retain(|c| {
            images.contains(c.id) && (c.owned || ready.iter().any(|r| r.image.id() == c.id))
        });
    }
}

/// A playing texture retains only its original poster, never a decoded clip.
/// Swapping the data preserves the image, its descriptor and all material handles.
struct Screen {
    id: AssetId<Image>,
    poster: Option<Vec<u8>>,
    next: Option<Duration>,
}

impl Screen {
    fn new(id: AssetId<Image>) -> Self {
        Self {
            id,
            poster: None,
            next: None,
        }
    }

    fn show(&mut self, images: &mut Assets<Image>, now: Duration, frame: Frame) -> bool {
        let Some(mut image) = images.get_mut(self.id) else {
            return false;
        };
        if image.texture_descriptor.format != TextureFormat::Rgba8UnormSrgb
            || image
                .data
                .as_ref()
                .is_none_or(|data| data.len() != frame.rgba.len())
        {
            return false;
        }
        let previous = image.data.replace(frame.rgba);
        if self.poster.is_none() {
            self.poster = previous;
        }
        let hold = frame.duration.clamp(MIN_FRAME, Duration::from_secs(10));
        // Preserve the track's timing through ordinary refresh jitter. After a
        // stall resume here instead of draining a burst of late frames.
        let due = self
            .next
            .filter(|due| now.saturating_sub(*due) < hold)
            .unwrap_or(now);
        self.next = Some(due.saturating_add(hold));
        true
    }

    fn restore(&mut self, images: &mut Assets<Image>) {
        if let Some(poster) = self.poster.take()
            && let Some(mut image) = images.get_mut(self.id)
        {
            image.data = Some(poster);
        }
        self.next = None;
    }
}

struct Playing {
    screen: Screen,
    stream: Stream,
}

impl Playing {
    fn advance(&mut self, images: &mut Assets<Image>, now: Duration) -> bool {
        if self.screen.next.is_some_and(|due| now < due) {
            return true;
        }
        match self.stream.try_recv() {
            Ok(frame) => self.screen.show(images, now, frame),
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => false,
        }
    }
}

#[derive(Default)]
struct Playback {
    playing: Vec<Playing>,
    failed: Vec<AssetId<Image>>,
    wanted: Vec<(usize, u32)>,
    suspended: bool,
    launch: Duration,
    rotation: Option<Duration>,
}

impl Playback {
    fn stop(&mut self, images: &mut Assets<Image>) {
        for mut player in self.playing.drain(..) {
            player.screen.restore(images);
        }
        self.wanted.clear();
        self.launch = Duration::ZERO;
        self.rotation = None;
    }

    fn select(&mut self, clips: &Clips, now: Duration) {
        self.wanted
            .retain(|&(i, _)| !self.failed.contains(&clips.0[i].id));
        self.wanted
            .sort_unstable_by_key(|&(index, area)| Reverse((area, index)));
        let count = self.wanted.len();
        let pixels = self
            .wanted
            .iter()
            .map(|&(i, _)| clips.0[i].pixels())
            .sum::<u32>();
        if count <= MAX_STREAMS && pixels <= RESIDENT_PIXELS {
            self.rotation = None;
            return;
        }
        // The large surface gets the first turn. Smaller previews must
        // eventually get a turn too, even if the user never scrolls.
        let start = *self.rotation.get_or_insert(now);
        let shift = now.saturating_sub(start).as_secs() / QUANTUM.as_secs();
        self.wanted.rotate_left(shift as usize % count);
        let mut room = RESIDENT_PIXELS;
        let mut slots = MAX_STREAMS;
        self.wanted.retain(|&(index, _)| {
            let clip = &clips.0[index];
            if slots == 0 || clip.pixels() > room {
                return false;
            }
            slots -= 1;
            room -= clip.pixels();
            true
        });
    }

    fn tick(&mut self, clips: &Clips, images: &mut Assets<Image>, now: Duration) {
        self.select(clips, now);
        // Retain every active texture between uploads. A crowded table shares
        // bandwidth across successive renders instead of reverting to stills.
        if self.playing.len() > 1 {
            self.playing.rotate_left(1);
        }
        let mut remaining = FRAME_PIXELS;
        self.playing.retain_mut(|p| {
            let id = p.screen.id;
            if let Some(&(i, _)) = self.wanted.iter().find(|&&(i, _)| clips.0[i].id == id) {
                let cost = clips.0[i].pixels();
                if cost > remaining || p.screen.next.is_some_and(|due| now < due) {
                    return true;
                }
                let previous = p.screen.next;
                if p.advance(images, now) {
                    if p.screen.next != previous {
                        remaining -= cost;
                    }
                    return true;
                }
                self.failed.push(id);
            }
            p.screen.restore(images);
            false
        });
        if now < self.launch {
            return;
        }
        for &(i, _) in &self.wanted {
            let clip = &clips.0[i];
            if self.failed.contains(&clip.id) || self.playing.iter().any(|p| p.screen.id == clip.id)
            {
                continue;
            }
            self.launch = now.saturating_add(LAUNCH_INTERVAL);
            if let Some(stream) =
                Stream::start(clip.webp.clone(), clip.meta.width, clip.meta.height)
            {
                self.playing.push(Playing {
                    screen: Screen::new(clip.id),
                    stream,
                });
            } else {
                self.failed.push(clip.id);
            }
            break;
        }
    }
}

type Surface<'w> = (
    Option<&'w CosmeticPreview>,
    Option<&'w ImageNode>,
    &'w InheritedVisibility,
    &'w ComputedNode,
    &'w UiGlobalTransform,
    Option<&'w CalculatedClip>,
);
type Surfaces<'w, 's> =
    Query<'w, 's, Surface<'static>, Or<(With<CosmeticPreview>, With<ImageNode>)>>;

fn visible_area(rect: Rect, window: Option<Rect>, clip: Option<&CalculatedClip>) -> u32 {
    let rect = window.map_or(rect, |window| rect.intersect(window));
    let rect = clip
        .and_then(crate::shellkit::clip_bounds)
        .map_or(rect, |bounds| rect.intersect(bounds));
    (rect.width() * rect.height()) as u32
}

fn demand(
    wanted: &mut Vec<(usize, u32)>,
    clips: &Clips,
    worn: Option<&Worn>,
    surfaces: &Surfaces,
    window: Option<Rect>,
) {
    wanted.clear();
    // A material can paint many backs, fans, a library and the same preview.
    // Rank each distinct image once, with table art above small thumbnails.
    if let Some(worn) = worn {
        for (i, clip) in clips.0.iter().enumerate() {
            if worn.wears(clip.id) {
                wanted.push((i, 100_000));
            }
        }
    }
    for (preview, image, visible, node, transform, clip) in surfaces {
        if !visible.get() {
            continue;
        }
        let Some(id) = preview
            .map(CosmeticPreview::image_id)
            .or_else(|| image.map(|n| n.image.id()))
        else {
            continue;
        };
        let Some(i) = clips.0.iter().position(|c| c.id == id) else {
            continue;
        };
        let area = visible_area(
            Rect::from_center_size(transform.translation, node.size()),
            window,
            clip,
        );
        if area == 0 {
            continue;
        }
        if let Some((_, best)) = wanted.iter_mut().find(|(index, _)| *index == i) {
            *best = (*best).max(area);
        } else {
            wanted.push((i, area));
        }
    }
}

#[allow(clippy::too_many_arguments)] // scene visibility, player settings, image catalogue and clock
fn play(
    time: Res<Time<Real>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    windows: Query<&Window, With<PrimaryWindow>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    watch: Option<Res<quality::Watch>>,
    book: Res<Book>,
    worn: Option<Res<Worn>>,
    surfaces: Surfaces,
    images: Option<ResMut<Assets<Image>>>,
    mut playback: Local<Playback>,
) {
    for state in lifecycle.read() {
        playback.suspended = !matches!(state, AppLifecycle::Running);
    }
    let Some(mut images) = images else { return };
    let clips = &book.media.clips;
    playback
        .failed
        .retain(|id| clips.0.iter().any(|c| c.id == *id));
    let window = windows.single().ok();
    if clips.0.is_empty()
        || playback.suspended
        || watch.is_some_and(|w| w.hidden())
        || window.is_some_and(|w| !w.visible || w.physical_width() == 0 || w.physical_height() == 0)
        // A cosmetic's own animation is content, independent of automatic
        // graphics presets or background shader quality.
        || prefs.is_some_and(|p| p.all().reduce_motion)
    {
        playback.stop(&mut images);
        return;
    }
    let bounds = window.map(|w| Rect::from_corners(Vec2::ZERO, w.physical_size().as_vec2()));
    demand(
        &mut playback.wanted,
        clips,
        worn.as_deref(),
        &surfaces,
        bounds,
    );
    playback.tick(clips, &mut images, time.elapsed());
}

pub(in crate::lobby::advent) fn install(app: &mut App) {
    app.add_message::<AppLifecycle>().add_systems(
        PostUpdate,
        play.after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
            .after(bevy::ui::UiSystems::PostLayout)
            .run_if(resource_exists::<Time<Real>>),
    );
}
