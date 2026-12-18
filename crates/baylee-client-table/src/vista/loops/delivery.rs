//! Keep probing, hashing and network I/O off the renderer. Deliver each
//! verified file as soon as it arrives, without waiting for the other one.
use super::{Backend, FrontScene, KEEP, Loop, Loops, Vista, VistaClock, download};
use crate::media;
use bevy::prelude::*;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

struct Arrival {
    tavern: bool,
    backend: Backend,
    film: Option<(Arc<[u8]>, baylee_avif::Track)>,
}

#[derive(Default)]
pub(super) struct Delivery {
    receiver: Option<Mutex<mpsc::Receiver<Arrival>>>,
    attempt: u8,
    next: Option<Instant>,
}

// Keep the first verified movie for the whole session. Older signed pins
// authorize local playback only. Network requests always use the result of
// the shared update check and only the codec selected before that check.
fn deliver<A: Copy + Eq>(
    wanted: [bool; 2],
    local: &[[A; 2]],
    refresh: impl FnOnce() -> [A; 2],
    cached: impl Fn(A) -> Option<Arc<[u8]>>,
    load: impl Fn(A) -> Option<Arc<[u8]>>,
    send: impl Fn(bool, Option<Arc<[u8]>>) -> bool,
) {
    let mut playing = [None; 2];
    for (i, scenes) in local.iter().enumerate() {
        for (slot, &asset) in scenes.iter().enumerate() {
            if wanted[slot]
                && playing[slot].is_none()
                && !local[..i].iter().any(|pair| pair[slot] == asset)
                && let Some(bytes) = cached(asset)
            {
                if !send(slot == 1, Some(bytes)) {
                    return;
                }
                playing[slot] = Some(asset);
            }
        }
    }

    // Missing movies come first, world before tavern. An already playing
    // scene may need new bytes for the next launch, never a second handoff.
    let current = refresh();
    for (slot, asset) in current.into_iter().enumerate() {
        if wanted[slot] && playing[slot].is_none() && !send(slot == 1, load(asset)) {
            return;
        }
    }
    for (slot, asset) in current.into_iter().enumerate() {
        if playing[slot].is_some_and(|prior| prior != asset) {
            let _ = load(asset);
        }
    }
}

impl Delivery {
    fn start(&mut self, wanted: [bool; 2]) {
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(Mutex::new(rx));
        self.attempt += 1;
        if let Err(error) = std::thread::Builder::new()
            .name("baylee-vista".into())
            .spawn(move || {
                let backend = baylee_avif::preferred_backend();
                debug!(?backend, "Selected vista format");
                let select = |catalog| download::scenes(catalog, backend);
                let installed = media::installed();
                let previous = media::previous().unwrap_or_else(media::baseline);
                // Another worker may already have completed the update.
                let local = [media::catalog(), installed, previous, media::baseline()].map(select);
                deliver(
                    wanted,
                    &local,
                    || {
                        media::refresh();
                        select(media::catalog())
                    },
                    download::Asset::cached,
                    download::Asset::load,
                    |tavern, bytes| {
                        tx.send(Arrival {
                            tavern,
                            backend,
                            film: bytes.and_then(|data| {
                                let track = Loop::track(&data, backend)?;
                                debug!(tavern, "Vista track ready");
                                Some((data, track))
                            }),
                        })
                        .is_ok()
                    },
                );
            })
        {
            // Dropping tx also releases the loading screen at the next poll.
            warn!(%error, "Cannot start background loader");
        }
    }

    fn poll(&mut self, loops: &mut Loops, images: &mut Assets<Image>) {
        let Some(rx) = &mut self.receiver else { return };
        let rx = rx
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            match rx.try_recv() {
                Ok(Arrival {
                    tavern,
                    backend,
                    film,
                }) => {
                    let slot = usize::from(tavern);
                    if let Some(lp) = film.and_then(|(data, track)| {
                        Loop::start(tavern, data, backend, track, images, KEEP)
                    }) {
                        let _ = loops.slots[slot].set(lp);
                    } else {
                        debug!(tavern, "Vista unavailable, keeping the local still");
                    }
                    loops.waiting[slot] = false;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    loops.waiting = [false; 2];
                    self.receiver = None;
                    self.next = Some(
                        Instant::now()
                            + Duration::from_secs(if self.attempt == 1 { 30 } else { 180 }),
                    );
                    break;
                }
            }
        }
    }
}

pub(super) fn receive(
    mut loops: ResMut<Loops>,
    mut delivery: Local<Delivery>,
    clock: Res<VistaClock>,
    front: Res<FrontScene>,
    surfaces: Query<(&Vista, Has<super::super::Settled>)>,
    quality: Option<Res<crate::quality::InUse>>,
    mut images: ResMut<Assets<Image>>,
) {
    // Plain backgrounds never show the regular surfaces. The explicit
    // scenery shortcut can still reveal a surface without Settled.
    let active = clock.energy
        && !surfaces.is_empty()
        && (quality.is_none_or(|q| q.0.backdrop.share() > 0.0)
            || surfaces.iter().any(|(_, regular)| !regular));
    let current =
        active.then_some(!front.shown && surfaces.iter().any(|(v, _)| *v == Vista::Interior));
    if loops.current != current {
        loops.current = current;
    }
    if delivery.receiver.is_some() {
        delivery.poll(&mut loops, &mut images);
    }
    if !active
        || delivery.receiver.is_some()
        || delivery.attempt >= 3
        || delivery.next.is_some_and(|when| Instant::now() < when)
    {
        return;
    }
    let missing = [0, 1].map(|i| loops.slots[i].get().is_none());
    if missing.contains(&true) {
        // Retry in the background only, e.g. after reconnecting.
        if delivery.attempt == 0 {
            loops.waiting = missing;
        }
        delivery.start(missing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn plain_backdrop_skips_the_movie_and_releases_startup() {
        let mut quality = crate::quality::InUse::default();
        quality.0.backdrop = baylee_client_core::graphics::Backdrop::Plain;
        let mut clock = VistaClock::default();
        clock.advance(1, false, false);
        let mut app = App::new();
        app.insert_resource(clock)
            .insert_resource(quality)
            .init_resource::<Loops>()
            .init_resource::<FrontScene>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, receive);
        app.world_mut()
            .spawn((Vista::Front, crate::vista::Settled::default()));
        app.update();
        let loops = app.world().resource::<Loops>();
        assert!(loops.arrival_ready() && loops.tavern_ready());
        assert!(loops.current.is_none());
        assert_eq!(loops.waiting, [false; 2]);
    }

    #[test]
    fn cold_start_delivers_world_before_requesting_the_tavern() {
        let events = RefCell::new(Vec::new());
        deliver(
            [true, true],
            &[[false, true]],
            || [false, true],
            |_| None,
            |t| {
                events.borrow_mut().push((t, "request"));
                Some(Arc::from([1u8]))
            },
            |t, bytes| {
                assert!(bytes.is_some());
                events.borrow_mut().push((t, "deliver"));
                true
            },
        );
        assert_eq!(
            events.into_inner(),
            [
                (false, "request"),
                (false, "deliver"),
                (true, "request"),
                (true, "deliver")
            ]
        );
    }

    #[test]
    fn a_cached_scene_needs_no_request_and_is_not_blocked_by_an_offline_miss() {
        let arrivals = RefCell::new(Vec::new());
        deliver(
            [true, true],
            &[[false, true]],
            || [false, true],
            |t| t.then(|| Arc::from([0u8])),
            |t| {
                assert!(!t);
                assert_eq!(arrivals.borrow().len(), 1);
                None
            },
            |t, bytes| {
                arrivals.borrow_mut().push((t, bytes.is_some()));
                true
            },
        );
        assert_eq!(arrivals.into_inner(), [(true, true), (false, false)]);
    }

    #[test]
    fn both_local_hits_play_before_refresh_and_only_the_changed_file_is_prefetched() {
        let arrivals = RefCell::new(Vec::new());
        let loads = RefCell::new(Vec::new());
        deliver(
            [true, true],
            &[[1u8, 2], [3, 4]],
            || {
                assert_eq!(*arrivals.borrow(), [(false, 1), (true, 2)]);
                [1, 5]
            },
            |id| Some(Arc::from([id])),
            |id| {
                loads.borrow_mut().push(id);
                Some(Arc::from([id]))
            },
            |t, bytes| {
                arrivals.borrow_mut().push((t, bytes.unwrap()[0]));
                true
            },
        );
        assert_eq!(arrivals.into_inner(), [(false, 1), (true, 2)]);
        assert_eq!(loads.into_inner(), [5]);
    }

    #[test]
    fn a_previous_hit_survives_failed_prefetch_and_cold_miss_uses_the_new_revision_first() {
        let hits = RefCell::new(Vec::new());
        let loads = RefCell::new(Vec::new());
        let arrivals = RefCell::new(Vec::new());
        deliver(
            [true, true],
            &[[3u8, 4], [3, 4], [1, 2]],
            || {
                assert_eq!(*arrivals.borrow(), [(false, 1)]);
                [5, 6]
            },
            |id| {
                hits.borrow_mut().push(id);
                (id == 1).then(|| Arc::from([id]))
            },
            |id| {
                loads.borrow_mut().push(id);
                (id == 6).then(|| Arc::from([id]))
            },
            |t, bytes| {
                arrivals.borrow_mut().push((t, bytes.unwrap()[0]));
                true
            },
        );
        assert_eq!(hits.into_inner(), [3, 4, 1, 2]);
        assert_eq!(loads.into_inner(), [6, 5]);
        assert_eq!(arrivals.into_inner(), [(false, 1), (true, 6)]);
    }

    #[test]
    fn unchanged_cache_hit_needs_no_download_and_retries_skip_ready_slots() {
        deliver(
            [false, true],
            &[[1u8, 2]],
            || [3, 2],
            |id| {
                assert_eq!(id, 2);
                Some(Arc::from([id]))
            },
            |_| panic!("no movie request expected"),
            |t, bytes| t && bytes.is_some(),
        );
    }
}
