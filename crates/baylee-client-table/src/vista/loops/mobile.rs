//! Reduced decode and upload cost for the same eight-second vista animations.
//! Desktop tests cover the actual phone tracks without embedding them in desktop builds.
#[cfg(test)]
pub(super) const WORLD: &[u8] = include_bytes!("world-mobile.avif");
#[cfg(test)]
pub(super) const TAVERN: &[u8] = include_bytes!("tavern-mobile.avif");
pub(super) const THREADS: u32 = 2;

/// Quantise to the nearest sample, keeping the clock itself exact. At the
/// settled movie rate an early timer tick would otherwise repeat one frame
/// and skip its successor on the next slightly late tick.
pub(super) fn deadline(playhead: u64) -> u64 {
    playhead.saturating_add(500_000_000 / u64::from(super::super::PHONE_FILM_FPS))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_avif::{AlignedPlanes, Bounds, Matrix, Player, Sequence};

    #[test]
    fn phone_tracks_move_at_thirty_fps_and_decode_through_the_seam() {
        for (name, bytes) in [("world", WORLD), ("tavern", TAVERN)] {
            let seq = Sequence::read(bytes, &Bounds::SHIPPED_LOOP).expect(name);
            let track = &seq.colour;
            assert_eq!((track.width, track.height), (1280, 720));
            assert!(seq.repeats && seq.alpha.is_none());
            assert_eq!(track.samples.len(), 240);
            assert_eq!(track.duration_ns(), 8_000_000_000);
            let fps = u64::from(super::super::super::PHONE_FILM_FPS);
            assert_eq!(
                track.sample_at_ns(1_000_000_000, true),
                (0, usize::try_from(fps).unwrap())
            );
            for tick in 1..=480_u64 {
                let now = tick * 1_000_000_000 / fps;
                let jittered = if tick % 2 == 0 {
                    now - 4_000_000
                } else {
                    now + 4_000_000
                };
                assert_eq!(
                    track.sample_at_ns(deadline(jittered), true),
                    (tick / 240, usize::try_from(tick % 240).unwrap()),
                );
            }
            assert_eq!(track.sample_at_ns(8_000_000_000, true), (1, 0));
            let mut player =
                Player::open_static(bytes, &Bounds::SHIPPED_LOOP, THREADS).expect(name);
            let mut planes = AlignedPlanes::with_dimensions(track.width, track.height);
            assert_eq!(player.advance_aligned(&mut planes).expect(name), 0);
            assert!(matches!(planes.matrix, Matrix::Bt709) && !planes.full_range);
            assert_eq!((planes.y_stride, planes.c_stride), (1280, 768));
            let first = planes.data.clone();
            for index in 1..240 {
                assert_eq!(player.advance_aligned(&mut planes).expect(name), index);
                if index == 60 {
                    assert!(first != planes.data, "{name} stayed still");
                }
            }
            assert_eq!(player.advance_aligned(&mut planes).expect(name), 0);
            assert!(
                first == planes.data,
                "{name} did not return to its opening frame"
            );
        }
    }
}
