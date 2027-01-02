//! `AVFoundation`: it turns, scales and brings HDR down to BT.709 itself, on
//! the graphics chip.

#![allow(unsafe_code)]

use std::{
    path::{Path, PathBuf},
    ptr::NonNull,
};

use objc2::{
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_av_foundation::{
    AVAsset, AVAssetReader, AVAssetReaderAudioMixOutput, AVAssetReaderOutput, AVAssetReaderStatus,
    AVAssetReaderVideoCompositionOutput, AVAssetTrack, AVMediaTypeAudio, AVMediaTypeVideo,
    AVMutableVideoComposition, AVMutableVideoCompositionInstruction,
    AVMutableVideoCompositionLayerInstruction, AVURLAsset, AVURLAssetReferenceRestrictionsKey,
    AVVideoColorPrimaries_ITU_R_709_2, AVVideoTransferFunction_ITU_R_709_2,
    AVVideoYCbCrMatrix_ITU_R_709_2,
};
use objc2_core_foundation::{CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_core_media::{
    CMAudioFormatDescription, CMAudioFormatDescriptionGetStreamBasicDescription, CMSampleBuffer,
    CMTime, CMTimeRange,
};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange,
};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSURL};

use super::{Kind, Look, Part, Source, samples};
use crate::{Planes, encode::Refused, file::RATE};

/// `kAudioFormatLinearPCM`.
const PCM: u32 = u32::from_be_bytes(*b"lpcm");
/// Times are exact to a microsecond.
const SCALE: i32 = 1_000_000;

const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

fn time(ms: u32) -> CMTime {
    // SAFETY: takes two numbers.
    unsafe { CMTime::new(i64::from(ms) * 1000, SCALE) }
}

/// A file that could be opened. Each reader opens it for itself: the system's
/// objects are not for several threads, and it takes no time.
pub(super) struct Opened {
    path: PathBuf,
    kind: Kind,
    pub look: Look,
}

impl Opened {
    pub(super) fn new(path: &Path, kind: Kind) -> Result<Self, Refused> {
        Ok(Self {
            path: path.into(),
            kind,
            look: Inside::open(path, kind)?.look,
        })
    }

    pub(super) fn read(&self, part: Part) -> Result<Box<dyn Source + '_>, Refused> {
        let file = Inside::open(&self.path, self.kind)?;
        Ok(Box::new(Reader::open(&file, part)?))
    }
}

/// A file's pictures and, where there is any, its sound.
struct Inside {
    asset: Retained<AVURLAsset>,
    video: Retained<AVAssetTrack>,
    audio: Option<Retained<AVAssetTrack>>,
    look: Look,
    /// From the picture as it is stored to how it is shown, its corner at 0.
    turn: CGAffineTransform,
}

impl Inside {
    fn open(path: &Path, kind: Kind) -> Result<Self, Refused> {
        if kind != Kind::Mp4 {
            return Err(missing("this kind of file"));
        }
        let path = path.to_str().ok_or(missing("the file's name"))?;
        // SAFETY: only reads what the file says. The option forbids it to
        // name any other file or address, which the players would fetch.
        unsafe {
            let url = NSURL::fileURLWithPath(&NSString::from_str(path));
            let all = NSNumber::new_usize(usize::from(u16::MAX));
            let options = NSDictionary::<NSString, AnyObject>::from_slices(
                &[AVURLAssetReferenceRestrictionsKey],
                &[&all],
            );
            let asset = AVURLAsset::URLAssetWithURL_options(&url, Some(&options));
            let first = |kind| {
                #[allow(deprecated)] // The one after it answers on a queue of its own.
                let tracks = AVAsset::tracksWithMediaType(&asset, kind);
                tracks.firstObject()
            };
            let video = AVMediaTypeVideo
                .and_then(first)
                .ok_or(missing("a picture"))?;
            let audio = AVMediaTypeAudio.and_then(first);
            let stored = CGRect::new(CGPoint::new(0., 0.), video.naturalSize());
            let turn = video.preferredTransform();
            let shown = corners(turn, stored);
            let seconds = asset.duration().seconds();
            let side = |side: f64| {
                if (1. ..65536.).contains(&side) {
                    side.round() as u32
                } else {
                    0
                }
            };
            let look = Look {
                size: (side(shown.size.width), side(shown.size.height)),
                ms: if (0. ..1e6).contains(&seconds) {
                    (seconds * 1000.).round() as u32
                } else {
                    0
                },
                rate: video.nominalFrameRate(),
                channels: audio.as_deref().map_or(0, channels),
            };
            if look.size.0 == 0 || look.size.1 == 0 || look.ms == 0 {
                return Err(missing("a picture"));
            }
            let turn = CGAffineTransform {
                tx: turn.tx - shown.origin.x,
                ty: turn.ty - shown.origin.y,
                ..turn
            };
            Ok(Self {
                audio: audio.filter(|_| look.channels > 0),
                asset,
                video,
                look,
                turn,
            })
        }
    }
}

/// The upright box around a turned one.
fn corners(turn: CGAffineTransform, of: CGRect) -> CGRect {
    let at = |x: f64, y: f64| {
        let (x, y) = (x * of.size.width, y * of.size.height);
        (
            turn.a * x + turn.c * y + turn.tx,
            turn.b * x + turn.d * y + turn.ty,
        )
    };
    let all = [at(0., 0.), at(1., 0.), at(0., 1.), at(1., 1.)];
    let least = all
        .iter()
        .fold((f64::MAX, f64::MAX), |m, p| (m.0.min(p.0), m.1.min(p.1)));
    let most = all
        .iter()
        .fold((f64::MIN, f64::MIN), |m, p| (m.0.max(p.0), m.1.max(p.1)));
    CGRect::new(
        CGPoint::new(least.0, least.1),
        CGSize::new(most.0 - least.0, most.1 - least.1),
    )
}

/// One or two: what has more is mixed down.
fn channels(track: &AVAssetTrack) -> u8 {
    // SAFETY: an audio track describes itself by audio descriptions, and the
    // answer lives as long as the description, which is held here.
    unsafe {
        let Some(first) = track.formatDescriptions().firstObject() else {
            return 0;
        };
        let description = &*Retained::as_ptr(&first).cast::<CMAudioFormatDescription>();
        CMAudioFormatDescriptionGetStreamBasicDescription(description)
            .as_ref()
            .map_or(0, |d| u8::try_from(d.mChannelsPerFrame.min(2)).unwrap_or(2))
    }
}

/// One reader for the pictures and one for the sound: a common one stops when
/// either is not read in time.
struct Reader {
    pictures: (Retained<AVAssetReader>, Retained<AVAssetReaderOutput>),
    sound: Option<(Retained<AVAssetReader>, Retained<AVAssetReaderOutput>)>,
    part: Part,
    channels: usize,
    /// Samples of each channel already given away.
    heard: usize,
    last: Option<u32>,
}

// SAFETY: a reader and its outputs may be used from any thread, one at a
// time, and `&mut self` is all that reaches them.
unsafe impl Send for Reader {}

impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: may be called in every state.
        unsafe {
            self.pictures.0.cancelReading();
            if let Some((reader, _)) = &self.sound {
                reader.cancelReading();
            }
        }
    }
}

fn start(
    asset: &AVAsset,
    output: Retained<AVAssetReaderOutput>,
    part: Part,
) -> Result<(Retained<AVAssetReader>, Retained<AVAssetReaderOutput>), Refused> {
    // SAFETY: a fresh reader that gets one output for a track of its asset,
    // and everything is set before it starts.
    unsafe {
        let reader = AVAssetReader::assetReaderWithAsset_error(asset).map_err(|e| Refused {
            what: "a reader",
            code: i32::try_from(e.code()).unwrap_or(0),
        })?;
        output.setAlwaysCopiesSampleData(false);
        if !reader.canAddOutput(&output) {
            return Err(missing("a reader's output"));
        }
        reader.addOutput(&output);
        reader.setTimeRange(CMTimeRange::new(time(part.from), time(part.ms)));
        if !reader.startReading() {
            return Err(failed(&reader));
        }
        Ok((reader, output))
    }
}

fn failed(reader: &AVAssetReader) -> Refused {
    // SAFETY: may be asked in every state.
    let error = unsafe { reader.error() };
    Refused {
        what: "reading on",
        code: error.map_or(0, |e| i32::try_from(e.code()).unwrap_or(0)),
    }
}

/// The next piece, or none at the end.
fn next(
    (reader, output): &(Retained<AVAssetReader>, Retained<AVAssetReaderOutput>),
) -> Result<Option<Retained<CMSampleBuffer>>, Refused> {
    // SAFETY: the reader has been started with this output.
    unsafe {
        let piece = output.copyNextSampleBuffer();
        if piece.is_none() && reader.status() != AVAssetReaderStatus::Completed {
            return Err(failed(reader));
        }
        Ok(piece)
    }
}

impl Reader {
    fn open(file: &Inside, part: Part) -> Result<Self, Refused> {
        let pictures = start(&file.asset, Self::scene(file, part), part)?;
        let sound = match &file.audio {
            None => None,
            Some(track) => {
                let settings = sound_settings(file.look.channels);
                // SAFETY: a track of this asset, and settings of the kinds
                // that the headers name for each key.
                let output = unsafe {
                    AVAssetReaderAudioMixOutput::assetReaderAudioMixOutputWithAudioTracks_audioSettings(
                        &NSArray::from_slice(&[&**track]),
                        Some(&settings),
                    )
                };
                Some(start(&file.asset, output.into_super(), part)?)
            }
        };
        Ok(Self {
            pictures,
            sound,
            part,
            channels: file.look.channels.into(),
            heard: 0,
            last: None,
        })
    }

    /// The pictures as they are to be shown.
    fn scene(file: &Inside, part: Part) -> Retained<AVAssetReaderOutput> {
        let (wide, high) = (f64::from(part.size.wide), f64::from(part.size.high));
        let (by_x, by_y) = (
            wide / f64::from(file.look.size.0),
            high / f64::from(file.look.size.1),
        );
        let turn = file.turn;
        let turn = CGAffineTransform {
            a: turn.a * by_x,
            b: turn.b * by_y,
            c: turn.c * by_x,
            d: turn.d * by_y,
            tx: turn.tx * by_x,
            ty: turn.ty * by_y,
        };
        // SAFETY: fresh objects, set up on this thread, each from a track of
        // this asset, before anything reads from them.
        unsafe {
            let layer =
                AVMutableVideoCompositionLayerInstruction::videoCompositionLayerInstructionWithAssetTrack(
                    &file.video,
                );
            layer.setTransform_atTime(turn, time(0));
            let whole = AVMutableVideoCompositionInstruction::videoCompositionInstruction();
            whole.setTimeRange(CMTimeRange::new(
                time(0),
                time(file.look.ms.saturating_add(1000)),
            ));
            whole.setLayerInstructions(&NSArray::from_retained_slice(&[layer.into_super()]));
            let scene = AVMutableVideoComposition::videoComposition();
            scene.setRenderSize(CGSize::new(wide, high));
            let rate = file.look.rate();
            if rate >= file.look.rate {
                // Exactly the file's pictures, also where their pace changes.
                scene.setSourceTrackIDForFrameTiming(file.video.trackID());
            }
            let each = f64::from(SCALE) / f64::from(rate.clamp(1., 31.));
            scene.setFrameDuration(CMTime::new(each.round() as i64, SCALE));
            scene.setColorPrimaries(AVVideoColorPrimaries_ITU_R_709_2);
            scene.setColorTransferFunction(AVVideoTransferFunction_ITU_R_709_2);
            scene.setColorYCbCrMatrix(AVVideoYCbCrMatrix_ITU_R_709_2);
            scene.setInstructions(&NSArray::from_retained_slice(&[
                ProtocolObject::from_retained(whole.into_super()),
            ]));
            let format = NSNumber::new_u32(kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange);
            let settings = NSDictionary::<NSString, AnyObject>::from_slices(
                &[&*NSString::from_str("PixelFormatType")],
                &[&format],
            );
            let output = AVAssetReaderVideoCompositionOutput::assetReaderVideoCompositionOutputWithVideoTracks_videoSettings(
                &NSArray::from_slice(&[&*file.video]),
                Some(&settings),
            );
            output.setVideoComposition(Some(&scene));
            output.into_super()
        }
    }
}

fn sound_settings(channels: u8) -> Retained<NSDictionary<NSString, AnyObject>> {
    let key = NSString::from_str;
    let keys = [
        key("AVFormatIDKey"),
        key("AVSampleRateKey"),
        key("AVNumberOfChannelsKey"),
        key("AVLinearPCMBitDepthKey"),
        key("AVLinearPCMIsFloatKey"),
        key("AVLinearPCMIsBigEndianKey"),
        key("AVLinearPCMIsNonInterleaved"),
    ];
    let values = [
        NSNumber::new_u32(PCM),
        NSNumber::new_f64(f64::from(RATE)),
        NSNumber::new_u8(channels),
        NSNumber::new_u8(32),
        NSNumber::new_bool(true),
        NSNumber::new_bool(false),
        NSNumber::new_bool(false),
    ];
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<&AnyObject> = values.iter().map(|v| -> &AnyObject { v }).collect();
    NSDictionary::from_slices(&keys, &values)
}

impl Source for Reader {
    fn picture(&mut self, into: &mut Planes) -> Result<Option<u32>, Refused> {
        loop {
            let Some(piece) = next(&self.pictures)? else {
                return Ok(None);
            };
            // SAFETY: a live piece; what it hands out is held or a number.
            let (at, pixels) = unsafe {
                let at = piece.presentation_time_stamp().seconds() * 1000.;
                (at - f64::from(self.part.from), piece.image_buffer())
            };
            let Some(pixels) = pixels else { continue };
            let at = at.round().clamp(0., f64::from(self.part.ms)) as u32;
            // Two pictures in one millisecond, or one from before the part.
            if at >= self.part.ms || self.last.is_some_and(|last| at <= last) {
                continue;
            }
            copy(&pixels, into)?;
            self.last = Some(at);
            return Ok(Some(at));
        }
    }

    fn sound(&mut self, into: &mut Vec<f32>) -> Result<bool, Refused> {
        let Some(sound) = &self.sound else {
            return Ok(false);
        };
        let most = samples(self.part.ms);
        let Some(piece) = next(sound)? else {
            return Ok(false);
        };
        // SAFETY: a live piece of samples in the form that was asked for:
        // 32-bit numbers, channel beside channel. `copy_data_bytes` checks
        // that so many bytes are there and writes them to a buffer as long.
        unsafe {
            let Some(data) = piece.data_buffer() else {
                return Ok(true);
            };
            let len = data.data_length() / 4 / self.channels * self.channels;
            let mut fresh = vec![0f32; len];
            if len > 0 {
                let to = NonNull::from(&mut fresh[..]).cast();
                let code = data.copy_data_bytes(0, len * 4, to);
                if code != 0 {
                    return Err(Refused {
                        what: "sound",
                        code,
                    });
                }
            }
            // Where the file leaves a gap it is silent, and what is from
            // before the part is not heard.
            let at = piece.presentation_time_stamp().seconds() - f64::from(self.part.from) / 1000.;
            let at = (at * f64::from(RATE)).round() as i64;
            let gap = at - self.heard as i64;
            let silent = usize::try_from(gap.max(0))
                .unwrap_or(0)
                .min(most - self.heard);
            into.resize(into.len() + silent * self.channels, 0.);
            self.heard += silent;
            let skip = usize::try_from((-gap).max(0)).unwrap_or(0) * self.channels;
            let fresh = fresh.get(skip..).unwrap_or_default();
            let fresh = &fresh[..fresh.len().min((most - self.heard) * self.channels)];
            into.extend(fresh);
            self.heard += fresh.len() / self.channels;
        }
        Ok(true)
    }
}

fn copy(pixels: &CVPixelBuffer, into: &mut Planes) -> Result<(), Refused> {
    let size = into.size();
    let (wide, high) = (size.wide as usize, size.high as usize);
    if CVPixelBufferGetWidth(pixels) != wide
        || CVPixelBufferGetHeight(pixels) != high
        || CVPixelBufferGetPixelFormatType(pixels)
            != kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
    {
        return Err(missing("a picture of this size"));
    }
    // SAFETY: a live buffer, unlocked again below.
    let code = unsafe { CVPixelBufferLockBaseAddress(pixels, CVPixelBufferLockFlags::ReadOnly) };
    if code != 0 {
        return Err(Refused {
            what: "a picture",
            code,
        });
    }
    let mut to = into.samples_mut();
    let mut whole = true;
    for plane in 0..2 {
        let base = CVPixelBufferGetBaseAddressOfPlane(pixels, plane)
            .cast_const()
            .cast::<u8>();
        let pitch = CVPixelBufferGetBytesPerRowOfPlane(pixels, plane);
        let lines = high >> plane;
        let (here, rest) = to.split_at_mut(wide * lines);
        to = rest;
        if base.is_null() || pitch < wide * 2 {
            whole = false;
            break;
        }
        for (at, line) in here.chunks_exact_mut(wide).enumerate() {
            // SAFETY: locked above, and its size and format are compared: the
            // plane has `lines` lines, `pitch` bytes apart, each long enough.
            // Lines are aligned for far more than two bytes.
            let from = unsafe { std::slice::from_raw_parts(base.add(at * pitch).cast(), wide) };
            line.copy_from_slice(from);
        }
    }
    // SAFETY: locked above, and nothing borrows from it any more.
    unsafe { CVPixelBufferUnlockBaseAddress(pixels, CVPixelBufferLockFlags::ReadOnly) };
    if whole {
        Ok(())
    } else {
        Err(missing("a picture's memory"))
    }
}
