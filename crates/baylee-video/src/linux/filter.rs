//! `libavfilter` 9 to 12 (`FFmpeg` 6, 7, 8 and 9), which reads, decodes, turns
//! and scales a file by one line of text, and the little of `libavformat`
//! that says what is in the file.
//!
//! What lies where was read off the same headers as in [`super::codec`].
//! [`system`] lets the library make a picture whose colours are known and
//! looks for them before it is used at all.

use std::{
    ffi::{CStr, CString, c_char, c_int},
    ptr::null_mut,
    sync::OnceLock,
};

use baylee_avif::linux_library::Library;

use super::{END, Field, Frame, Ptr, api, check, field, missing};
use crate::encode::Refused;

/// `AV_FRAME_DATA_DISPLAYMATRIX`.
const MATRIX: c_int = 6;

/// An `AVRational`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Ratio(c_int, c_int);

impl Ratio {
    /// None where it says nothing.
    pub(crate) fn value(self) -> Option<f64> {
        (self.0 > 0 && self.1 > 0).then(|| f64::from(self.0) / f64::from(self.1))
    }
}

/// The beginning of an `AVFrameSideData`.
#[repr(C)]
pub(crate) struct Side {
    kind: c_int,
    data: *const u8,
    len: usize,
}

api! { Api {
    avfilter_version() -> u32;
    avformat_version() -> u32;
    avutil_version() -> u32;
    av_log_set_level(c_int);
    av_opt_find(Ptr, *const c_char, *const c_char, c_int, c_int) -> *const Field;
    av_find_input_format(*const c_char) -> Ptr;
    avformat_open_input(*mut Ptr, *const c_char, Ptr, *mut Ptr) -> c_int;
    avformat_find_stream_info(Ptr, *mut Ptr) -> c_int;
    avformat_close_input(*mut Ptr);
    av_find_best_stream(Ptr, c_int, c_int, c_int, *mut Ptr, c_int) -> c_int;
    avfilter_graph_alloc() -> Ptr;
    avfilter_graph_free(*mut Ptr);
    avfilter_graph_parse_ptr(Ptr, *const c_char, *mut Ptr, *mut Ptr, Ptr) -> c_int;
    avfilter_graph_config(Ptr, Ptr) -> c_int;
    avfilter_graph_get_filter(Ptr, *const c_char) -> Ptr;
    av_buffersink_get_frame(Ptr, *mut Frame) -> c_int;
    av_buffersink_get_time_base(Ptr) -> Ratio;
    av_buffersink_get_frame_rate(Ptr) -> Ratio;
    av_buffersink_get_sample_aspect_ratio(Ptr) -> Ratio;
    av_buffersink_get_channels(Ptr) -> c_int;
    av_frame_alloc() -> *mut Frame;
    av_frame_free(*mut *mut Frame);
    av_frame_unref(*mut Frame);
    av_frame_get_side_data(*const Frame, c_int) -> *const Side;
}}

/// Where the rest lies, in bytes from each object's start.
struct Places {
    /// `AVFormatContext.duration`, with `start_time` before it.
    duration: usize,
    /// `AVFormatContext.probesize`, which the library itself can tell.
    probe: usize,
    /// `AVFrame.color_range`, with `color_primaries`, `color_trc` and
    /// `colorspace` behind it.
    colour: usize,
}

/// `AVFormatContext.nb_streams`, and the list behind it.
const STREAMS: (usize, usize) = (44, 48);
/// `AVStream.avg_frame_rate`.
const RATE: usize = 88;
/// `AVFrame.pts`.
const PTS: usize = 136;

impl Api {
    const fn places(&self) -> Places {
        match self.major {
            9 => Places {
                duration: 72,
                probe: 104,
                colour: 320,
            },
            10 => Places {
                duration: 104,
                probe: 136,
                colour: 296,
            },
            _ => Places {
                duration: 104,
                probe: 136,
                colour: 280,
            },
        }
    }
}

/// The system's library, found once.
pub(crate) fn system() -> Result<&'static Api, Refused> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let api = Api::symbols(&Library::avfilter(&[12, 11, 10, 9])?)?;
        // SAFETY: all three take nothing and answer with a number.
        let (filter, format, util) = unsafe {
            (
                (api.avfilter_version)() >> 16,
                (api.avformat_version)() >> 16,
                (api.avutil_version)() >> 16,
            )
        };
        if filter != api.major || format != filter + 51 || util != filter + 49 {
            return None;
        }
        // SAFETY: takes a number. Nothing but what ends the process is worth a line.
        unsafe { (api.av_log_set_level)(0) };
        // Limited range, BT.2020, HDR10's light: 1, 9, 16, 9. And the second
        // of two pictures, 25 a second, is shown after 40 ms.
        let mut known = Graph::open(
            &api,
            "color=s=64x64:r=25:d=0.08,format=yuv420p10le,setparams=range=limited:\
             color_primaries=bt2020:color_trc=smpte2084:colorspace=bt2020nc,buffersink@out",
        )
        .ok()?;
        let first = known.next().ok()??.colour();
        let second = known.next().ok()??.seconds()?;
        drop(known);
        (first == [1, 9, 16, 9] && (second - 0.04).abs() < 1e-6).then_some(api)
    })
    .as_ref()
    .ok_or(missing("the system's libavfilter"))
}

/// An open file, as far as it says what is in it.
pub(crate) struct Inside<'a> {
    api: &'a Api,
    context: Ptr,
}

impl Drop for Inside<'_> {
    fn drop(&mut self) {
        // SAFETY: opened by this library, and nothing is used after this.
        unsafe { (self.api.avformat_close_input)(&raw mut self.context) };
    }
}

impl<'a> Inside<'a> {
    pub(crate) fn open(api: &'a Api, path: &str, format: &CStr) -> Result<Self, Refused> {
        let path = CString::new(path).map_err(|_| missing("the file's name"))?;
        let mut inside = Self {
            api,
            context: null_mut(),
        };
        // SAFETY: two words that end with a zero and live until the calls are
        // over, and an empty place for the context. Where opening fails it
        // stays empty, and `drop` takes that for nothing.
        unsafe {
            let format = (api.av_find_input_format)(format.as_ptr());
            if format.is_null() {
                return Err(missing("this kind of file"));
            }
            let context = &raw mut inside.context;
            check(
                "the file",
                (api.avformat_open_input)(context, path.as_ptr(), format, null_mut()),
            )?;
            check(
                "what is in the file",
                (api.avformat_find_stream_info)(inside.context, null_mut()),
            )?;
            let probe = field(api.av_opt_find, inside.context, c"probesize");
            if probe.and_then(|f| usize::try_from(f.offset).ok()) != Some(api.places().probe) {
                return Err(missing("a layout we know"));
            }
        }
        Ok(inside)
    }

    /// From when to when it goes, in seconds.
    pub(crate) fn time(&self) -> (f64, f64) {
        // SAFETY: a live context, whose two numbers lie where the headers of
        // this version put them: `open` has asked the library about another.
        let [start, long] = unsafe {
            self.context
                .byte_add(self.api.places().duration - 8)
                .cast::<[i64; 2]>()
                .read()
        };
        // The least number there is says that it is not known.
        let seconds = |micro: i64| {
            if micro == i64::MIN {
                0.
            } else {
                micro as f64 / 1e6
            }
        };
        (seconds(start), seconds(long).max(0.))
    }

    /// The pictures (0) or the sound (1) that a player would take, if this
    /// system can decode them.
    pub(crate) fn stream(&self, kind: c_int) -> Option<c_int> {
        let mut decoder = null_mut();
        // SAFETY: a live context, and a place for the decoder, which makes the
        // library pass over what it has none for.
        let found = unsafe {
            (self.api.av_find_best_stream)(self.context, kind, -1, -1, &raw mut decoder, 0)
        };
        (found >= 0).then_some(found)
    }

    /// How many pictures a second a stream has on average.
    pub(crate) fn rate(&self, stream: c_int) -> Option<f64> {
        let at = usize::try_from(stream).ok()?;
        // SAFETY: a live context with a list of its streams and their number;
        // the place asked for is compared with it. Each entry is a stream
        // that lives as long as the context.
        unsafe {
            let count = self.context.byte_add(STREAMS.0).cast::<u32>().read();
            if at >= count as usize {
                return None;
            }
            let list = self.context.byte_add(STREAMS.1).cast::<*const Ptr>().read();
            list.add(at).read().byte_add(RATE).cast::<Ratio>().read()
        }
        .value()
    }
}

/// Filters from a file to where their results are fetched.
pub(crate) struct Graph<'a> {
    api: &'a Api,
    filters: Ptr,
    sink: Ptr,
    frame: *mut Frame,
}

// SAFETY: the library's objects may be used from any thread, one at a time,
// and `&mut self` is all that reaches them.
unsafe impl Send for Graph<'_> {}

impl Drop for Graph<'_> {
    fn drop(&mut self) {
        // SAFETY: each place holds an object of ours or null, which the
        // library takes for nothing. The sink belongs to the graph.
        unsafe {
            (self.api.av_frame_free)(&raw mut self.frame);
            (self.api.avfilter_graph_free)(&raw mut self.filters);
        }
    }
}

impl<'a> Graph<'a> {
    /// `line` ends with `buffersink@out` or `abuffersink@out`.
    pub(crate) fn open(api: &'a Api, line: &str) -> Result<Self, Refused> {
        let words = CString::new(line).map_err(|_| missing("a filter"))?;
        let name = if line.ends_with("abuffersink@out") {
            c"abuffersink@out"
        } else {
            c"buffersink@out"
        };
        // SAFETY: functions that only make objects, which `drop` gives back,
        // and a line that ends with a zero. All the filters in it are joined,
        // so nothing is left over to be told of.
        unsafe {
            let mut graph = Self {
                api,
                filters: (api.avfilter_graph_alloc)(),
                sink: null_mut(),
                frame: (api.av_frame_alloc)(),
            };
            if graph.filters.is_null() || graph.frame.is_null() {
                return Err(missing("memory"));
            }
            check(
                "the filters",
                (api.avfilter_graph_parse_ptr)(
                    graph.filters,
                    words.as_ptr(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                ),
            )?;
            check(
                "the filters together",
                (api.avfilter_graph_config)(graph.filters, null_mut()),
            )?;
            graph.sink = (api.avfilter_graph_get_filter)(graph.filters, name.as_ptr());
            if graph.sink.is_null() {
                return Err(missing("the filters' end"));
            }
            Ok(graph)
        }
    }

    /// The next picture or piece of sound, or none after the last.
    pub(crate) fn next(&mut self) -> Result<Option<Shot<'_>>, Refused> {
        // SAFETY: a live frame, emptied before it is filled again, and the
        // sink of a graph that is set up.
        let code = unsafe {
            (self.api.av_frame_unref)(self.frame);
            (self.api.av_buffersink_get_frame)(self.sink, self.frame)
        };
        if code == END {
            return Ok(None);
        }
        check("reading on", code)?;
        Ok(Some(Shot { graph: self }))
    }

    /// Channels of the sound that comes out.
    pub(crate) fn channels(&self) -> c_int {
        // SAFETY: the sink of a graph that is set up.
        unsafe { (self.api.av_buffersink_get_channels)(self.sink) }
    }

    /// Pictures a second, as the file counts them.
    pub(crate) fn rate(&self) -> Option<f64> {
        // SAFETY: as above.
        unsafe { (self.api.av_buffersink_get_frame_rate)(self.sink) }.value()
    }

    /// How much wider a pixel is than high.
    pub(crate) fn aspect(&self) -> Option<f64> {
        // SAFETY: as above.
        unsafe { (self.api.av_buffersink_get_sample_aspect_ratio)(self.sink) }.value()
    }
}

/// What a graph just handed out. It is gone with the next.
pub(crate) struct Shot<'a> {
    graph: &'a Graph<'a>,
}

impl Shot<'_> {
    fn frame(&self) -> &Frame {
        // SAFETY: made with the graph and filled by `next`.
        unsafe { &*self.graph.frame }
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        let frame = self.frame();
        let side = |s: c_int| u32::try_from(s).unwrap_or(0);
        (side(frame.wide), side(frame.high))
    }

    /// Range, primaries, light and matrix, by the standards' numbers.
    pub(crate) fn colour(&self) -> [c_int; 4] {
        // SAFETY: a live frame, whose four numbers lie where the headers of
        // this version put them.
        unsafe {
            self.graph
                .frame
                .byte_add(self.graph.api.places().colour)
                .cast::<[c_int; 4]>()
                .read()
        }
    }

    /// When it is shown or heard, by the file's own clock.
    pub(crate) fn seconds(&self) -> Option<f64> {
        // SAFETY: a live frame and the sink it came from. Its time lies in the
        // same place in all versions.
        let (pts, base) = unsafe {
            (
                self.graph.frame.byte_add(PTS).cast::<i64>().read(),
                (self.graph.api.av_buffersink_get_time_base)(self.graph.sink),
            )
        };
        (pts != i64::MIN).then_some(pts as f64 * base.value()?)
    }

    /// How the camera was held: the first two numbers of the first two rows of
    /// what brings a pixel to its place.
    pub(crate) fn matrix(&self) -> Option<[i32; 4]> {
        // SAFETY: a live frame. What is found belongs to it, holds as many
        // bytes as it says, and is made of numbers.
        unsafe {
            let side =
                (self.graph.api.av_frame_get_side_data)(self.graph.frame, MATRIX).as_ref()?;
            if side.data.is_null() || side.len < 36 {
                return None;
            }
            let all = side.data.cast::<[i32; 9]>().read_unaligned();
            Some([all[0], all[1], all[3], all[4]])
        }
    }

    /// A line of a plane of two-byte samples, as long as asked. The graph must
    /// have been told to put out such a format, of this size.
    pub(crate) fn line(&self, plane: usize, at: usize, wide: usize) -> Option<&[u16]> {
        let frame = self.frame();
        let pitch = usize::try_from(*frame.pitch.get(plane)?).ok()?;
        let high = usize::try_from(frame.high).ok()? >> plane;
        let data = *frame.data.get(plane)?;
        if data.is_null() || pitch < wide * 2 || at >= high || wide > self.size().0 as usize {
            return None;
        }
        // SAFETY: the plane has `high` lines, `pitch` bytes apart, as P010
        // says, and both were just compared. The library aligns every line for
        // far more than two bytes.
        Some(unsafe { std::slice::from_raw_parts(data.add(at * pitch).cast(), wide) })
    }

    /// Sound in 32-bit numbers, channel beside channel. The graph must have
    /// been told to put it out so.
    pub(crate) fn samples(&self, channels: usize) -> &[f32] {
        let frame = self.frame();
        let count = usize::try_from(frame.samples).unwrap_or(0);
        if frame.data[0].is_null() || usize::try_from(self.graph.channels()) != Ok(channels) {
            return &[];
        }
        // SAFETY: so many samples of each channel lie there in one piece,
        // aligned for more than four bytes.
        unsafe { std::slice::from_raw_parts(frame.data[0].cast(), count * channels) }
    }
}
