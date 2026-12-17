//! Pick a single rendition before requesting any artwork. Exercise the
//! actual codec, reorder and surface-copy paths using only embedded bytes.

use super::{Backend, MotionPlayer};
use crate::Frame;
use std::sync::OnceLock;

// Eight synthetic frames at playmat size. Both share these ffmpeg options:
// -f lavfi -i color=white:s=1800x720:r=30 -vf fade=in:0:8 -frames:v 8 -an
// -pix_fmt yuv420p -colorspace bt709 -color_trc bt709 -color_primaries bt709
// -color_range tv -map_metadata -1
// AVIF: -c:v libsvtav1 -preset 9 -g 300 -crf 26 -loop 0 -svtav1-params
// pred-struct=1:hierarchical-levels=0:tile-rows=0:tile-columns=1:enable-tf=0:lp=2
// HEVC: -c:v libx265 -preset veryfast -vtag hvc1 -movflags +faststart -x265-params
// pools=2:frame-threads=1:no-info=1:open-gop=0:scenecut=0:b-adapt=0:bframes=3:colorprim=bt709:transfer=bt709:colormatrix=bt709:range=limited
const AVIF: &[u8] = include_bytes!("../tests/fixtures/probe.avif");
const HEVC: &[u8] = include_bytes!("../tests/fixtures/probe.mp4");

/// Select a single rendition for downloads in this process. Call this from
/// a worker because the first caller opens and exercises a device decoder.
/// Concurrent background and cosmetic requests share the same result.
#[must_use]
pub fn preferred_backend() -> Backend {
    static PREFERRED: OnceLock<Backend> = OnceLock::new();
    *PREFERRED.get_or_init(probe_backend)
}

/// Probe opaque, limited-range BT.709 playback without caching. Use
/// [`preferred_backend`] for downloads. Only [`Backend::HardwareHevc`] calls
/// for a HEVC download. Both other outcomes use the primary AVIF.
///
/// The result covers this profile at representative size. The real asset
/// still needs validation and may encounter e.g. a busy decoder later.
#[must_use]
pub fn probe_backend() -> Backend {
    let Ok(mut player) = MotionPlayer::open_static(AVIF, HEVC, 1) else {
        return Backend::SoftwareAv1;
    };
    // Prove the decoder can deliver a predicted picture in display order,
    // including the transfer from its native surface. Avoid software work
    // on machines where neither hardware decoder even opens.
    if player.backend() == Backend::SoftwareAv1
        || player.discard().is_err()
        || player.advance(&mut Frame::default()).is_err()
    {
        return Backend::SoftwareAv1;
    }
    player.backend()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bounds, Hevc, Player, Sequence};

    #[test]
    fn both_probe_clips_are_eligible_for_the_native_paths() {
        let sequence = Sequence::read(AVIF, &Bounds::COSMETIC).unwrap();
        let hevc = Hevc::read(HEVC, &Bounds::COSMETIC).unwrap();
        let av1 = &sequence.colour;
        assert!(sequence.alpha.is_none());
        assert_eq!((av1.width, av1.height, av1.samples.len()), (1800, 720, 8));
        super::super::configuration::av1(AVIF, av1).unwrap();
        assert!(super::super::equivalent(av1, &hevc.track));
        assert!(!hevc.presentation.is_sorted());
        let mut software = Player::open_static(AVIF, &Bounds::COSMETIC, 1).unwrap();
        let mut frame = Frame::default();
        software.discard().unwrap();
        assert_eq!(software.advance(&mut frame).unwrap().0, 1);
        assert_eq!((frame.width, frame.height), (1800, 720));
    }

    #[test]
    #[ignore = "requires a device with working hardware AV1 or HEVC"]
    fn preflight_selects_hardware() {
        let backend = preferred_backend();
        println!("Local download probe selected {backend:?}");
        assert_ne!(backend, Backend::SoftwareAv1);
        assert_eq!(
            std::thread::spawn(preferred_backend).join().unwrap(),
            backend
        );
    }
}
