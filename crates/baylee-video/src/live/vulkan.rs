//! The encoders of AMD's and Intel's chips, by Vulkan.
//!
//! `libavcodec` reaches the same ones by VA-API, but there it cannot change
//! the amount of data while it runs, nor make a picture from any but the last.

#![allow(unsafe_code)]

mod av1;
mod device;
mod h264;
mod h265;

use std::{
    collections::VecDeque,
    ffi::c_void,
    ptr::{null, null_mut},
    sync::Arc,
};

use vulkanalia_sys as vk;

use super::{Aim, Coder, From, How, Made};
use crate::{Codec, Size, encode::Refused};
use device::{Card, Shared, Things, check, missing, operation, range};

/// Pictures it keeps for later, as the one of NVIDIA does.
const KEPT: usize = 2;
/// Places for pictures: those it keeps, the last one and the next one.
const SLOTS: usize = KEPT + 2;
/// How long one picture may take before the card counts as gone.
const PATIENCE: u64 = 2_000_000_000;

/// What is known of a picture that later ones can be made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Old {
    /// Pictures since the last one that stood for itself.
    order: u32,
    /// The same without the loose ones.
    count: u32,
    /// Where it is kept, if it is.
    kept: Option<u8>,
    /// It stood for itself.
    key: bool,
}

/// One picture to make: what it is and what it is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Film {
    me: Old,
    loose: bool,
    /// Where it is put.
    slot: usize,
    /// Where the one lies that it is made from.
    from: Option<usize>,
    /// All that the other side still needs after it.
    old: [Option<Old>; SLOTS],
    /// Which one H.264 has to be told to drop, by its `count`.
    drop: Option<u32>,
}

/// Which picture lies where.
#[derive(Default)]
struct Slots {
    all: [Option<Old>; SLOTS],
    last: Option<usize>,
    order: u32,
    count: u32,
    /// What an H.264 decoder has beside those that are kept: it drops the
    /// oldest one itself when a picture comes that is not kept, and only then.
    window: VecDeque<u32>,
}

impl Slots {
    /// A picture goes in. The one that has to be dropped by name.
    fn slide(&mut self, me: Old) -> Option<u32> {
        let others = self.all.iter().flatten().filter_map(|old| old.kept);
        let room = KEPT + 1 - others.filter(|place| Some(*place) != me.kept).count();
        if me.kept.is_some() {
            (self.window.len() >= room)
                .then(|| self.window.pop_front())
                .flatten()
        } else {
            self.window.push_back(me.count);
            while self.window.len() > room {
                self.window.pop_front();
            }
            None
        }
    }

    fn kept(&self, place: u8) -> Option<usize> {
        self.all
            .iter()
            .position(|old| old.is_some_and(|old| old.kept == Some(place)))
    }

    /// What the next picture is. One whose past is not there stands for
    /// itself.
    fn plan(&mut self, how: How) -> Film {
        let from = match how.from {
            From::Nothing => None,
            From::Last => self.last,
            From::Kept(place) => self.kept(place),
        };
        if let (From::Kept(_), Some(from)) = (how.from, from) {
            // Whoever needs this lacks what came later, and a decoder of H.265
            // gives up at the name of a picture it has not got.
            let good = self.all[from];
            let later = |old: &Old| good.is_some_and(|good| old.order > good.order);
            self.all = self.all.map(|old| old.filter(|old| !later(old)));
            self.last = None;
        }
        let key = from.is_none();
        if key {
            *self = Self::default();
        }
        // The first place after one that stands for itself is the only one
        // H.264 has for it.
        let kept = how
            .keep
            .map(|place| if key { 0 } else { place })
            .filter(|place| usize::from(*place) < KEPT);
        let me = Old {
            order: self.order,
            count: self.count,
            kept,
            key,
        };
        let holds = |slot: &usize| {
            let kept = self.all[*slot].is_some_and(|old| old.kept.is_some());
            kept || self.last == Some(*slot) || from == Some(*slot)
        };
        let slot = (0..SLOTS).find(|slot| !holds(slot)).unwrap_or_default();
        let film = Film {
            me,
            loose: how.loose && !key,
            slot,
            from,
            old: self.all,
            drop: if how.loose && !key {
                None
            } else {
                self.slide(me)
            },
        };
        self.order += 1;
        if !film.loose {
            self.count += 1;
            for old in self.all.iter_mut().flatten() {
                if old.kept == kept {
                    old.kept = None;
                }
            }
            self.all[slot] = Some(me);
            self.last = Some(slot);
        }
        // Only what is kept and the last one can be asked for again.
        for (at, old) in self.all.iter_mut().enumerate() {
            if old.is_some_and(|old| old.kept.is_none()) && self.last != Some(at) {
                *old = None;
            }
        }
        film
    }
}

/// What a codec's own part says of a stream, which everything made for it has
/// to name. The parts point to each other, so they stay where they are.
struct Profile {
    _usage: Box<vk::VideoEncodeUsageInfoKHR>,
    _own: Box<Own>,
    info: Box<vk::VideoProfileInfoKHR>,
    list: Box<vk::VideoProfileListInfoKHR>,
}

enum Own {
    H264(vk::VideoEncodeH264ProfileInfoKHR),
    H265(vk::VideoEncodeH265ProfileInfoKHR),
    Av1(vk::VideoEncodeAV1ProfileInfoKHR),
}

impl Profile {
    fn new(codec: Codec, deep: bool) -> Self {
        let usage = Box::new(vk::VideoEncodeUsageInfoKHR {
            video_usage_hints: vk::VideoEncodeUsageFlagsKHR::CONFERENCING,
            video_content_hints: vk::VideoEncodeContentFlagsKHR::CAMERA,
            tuning_mode: vk::VideoEncodeTuningModeKHR::ULTRA_LOW_LATENCY,
            ..Default::default()
        });
        let next = (&raw const *usage).cast();
        let own = Box::new(match codec {
            Codec::H264 => Own::H264(vk::VideoEncodeH264ProfileInfoKHR {
                next,
                std_profile_idc: vk::video::STD_VIDEO_H264_PROFILE_IDC_HIGH,
                ..Default::default()
            }),
            Codec::H265 => Own::H265(vk::VideoEncodeH265ProfileInfoKHR {
                next,
                std_profile_idc: if deep {
                    vk::video::STD_VIDEO_H265_PROFILE_IDC_MAIN_10
                } else {
                    vk::video::STD_VIDEO_H265_PROFILE_IDC_MAIN
                },
                ..Default::default()
            }),
            Codec::Av1 => Own::Av1(vk::VideoEncodeAV1ProfileInfoKHR {
                next,
                std_profile: vk::video::STD_VIDEO_AV1_PROFILE_MAIN,
                ..Default::default()
            }),
        });
        let next: *const c_void = match &*own {
            Own::H264(own) => (&raw const *own).cast(),
            Own::H265(own) => (&raw const *own).cast(),
            Own::Av1(own) => (&raw const *own).cast(),
        };
        let depth = if deep {
            vk::VideoComponentBitDepthFlagsKHR::_10
        } else {
            vk::VideoComponentBitDepthFlagsKHR::_8
        };
        let info = Box::new(vk::VideoProfileInfoKHR {
            next,
            video_codec_operation: operation(codec).0,
            chroma_subsampling: vk::VideoChromaSubsamplingFlagsKHR::_420,
            luma_bit_depth: depth,
            chroma_bit_depth: depth,
            ..Default::default()
        });
        let list = Box::new(vk::VideoProfileListInfoKHR {
            profile_count: 1,
            profiles: &raw const *info,
            ..Default::default()
        });
        Self {
            _usage: usage,
            _own: own,
            info,
            list,
        }
    }

    fn list(&self) -> *const c_void {
        (&raw const *self.list).cast()
    }
}

/// What the chip can do with such a stream.
#[derive(Default)]
struct Limits {
    video: vk::VideoCapabilitiesKHR,
    encode: vk::VideoEncodeCapabilitiesKHR,
    /// H.265's blocks.
    h265: vk::VideoEncodeH265CapabilitiesKHR,
    /// AV1's steps.
    av1: vk::VideoEncodeAV1CapabilitiesKHR,
}

fn limits(card: &Card, codec: Codec, profile: &Profile) -> Result<Limits, Refused> {
    let mut h264 = vk::VideoEncodeH264CapabilitiesKHR::default();
    let mut h265 = vk::VideoEncodeH265CapabilitiesKHR::default();
    let mut av1 = vk::VideoEncodeAV1CapabilitiesKHR::default();
    let mut encode = vk::VideoEncodeCapabilitiesKHR {
        next: match codec {
            Codec::H264 => (&raw mut h264).cast(),
            Codec::H265 => (&raw mut h265).cast(),
            Codec::Av1 => (&raw mut av1).cast(),
        },
        ..Default::default()
    };
    let mut video = vk::VideoCapabilitiesKHR {
        next: (&raw mut encode).cast(),
        ..Default::default()
    };
    // SAFETY: a card of its instance; each part lives until the call returns.
    check("this kind of stream", unsafe {
        (card.system.video)(card.physical, &raw const *profile.info, &raw mut video)
    })?;
    // None of them points anywhere afterwards.
    video.next = null_mut();
    encode.next = null_mut();
    Ok(Limits {
        video,
        encode,
        h265,
        av1,
    })
}

/// The flags a picture of this format and use is made with.
fn format(
    card: &Card,
    profile: &Profile,
    format: vk::Format,
    usage: vk::ImageUsageFlags,
) -> Result<vk::ImageCreateFlags, Refused> {
    let wish = vk::PhysicalDeviceVideoFormatInfoKHR {
        next: profile.list(),
        image_usage: usage,
        ..Default::default()
    };
    let mut all = [vk::VideoFormatPropertiesKHR::default(); 16];
    let mut many = all.len() as u32;
    // SAFETY: room for so many.
    unsafe {
        (card.system.formats)(
            card.physical,
            &raw const wish,
            &raw mut many,
            all.as_mut_ptr(),
        );
    }
    all[..(many as usize).min(all.len())]
        .iter()
        .find(|one| one.format == format && one.image_tiling == vk::ImageTiling::OPTIMAL)
        .map(|one| one.image_create_flags)
        .ok_or(missing("a picture's format"))
}

/// Everything that one size needs.
struct Gear {
    things: Things,
    video: vk::VideoSessionKHR,
    headers: vk::VideoSessionParametersKHR,
    /// What goes before a picture that stands for itself.
    head: Vec<u8>,
    input: Shared,
    source: (vk::Image, vk::ImageView),
    past: (vk::Image, Vec<vk::ImageView>),
    output: Shared,
    orders: [vk::CommandBuffer; 2],
    copied: vk::Semaphore,
    done: vk::Fence,
    query: vk::QueryPool,
    extent: vk::Extent2D,
}

pub(super) struct Session {
    card: Arc<Card>,
    codec: Codec,
    /// Ten bits, which gain half a decibel in H.265 and AV1. H.264 in ten bits
    /// is decoded by next to nothing.
    deep: bool,
    profile: Profile,
    limits: Limits,
    gear: Gear,
    aim: Aim,
    /// What the encoder was told last.
    told: Option<Aim>,
    /// A picture went wrong, so nobody knows whether its orders still run.
    over: bool,
    slots: Slots,
}

// SAFETY: what it points to is its own or the card's, and `&mut self` is all
// that reaches it.
unsafe impl Send for Session {}

impl Session {
    pub(super) fn open(codec: Codec, aim: Aim) -> Result<Self, Refused> {
        let card = Card::open(codec)?;
        deepest(codec, |deep| {
            let profile = Profile::new(codec, deep);
            let limits = limits(&card, codec, &profile)?;
            let gear = Gear::new(&card, codec, deep, &profile, &limits, aim)?;
            Ok(Self {
                card: card.clone(),
                codec,
                deep,
                profile,
                limits,
                gear,
                aim,
                told: None,
                over: false,
                slots: Slots::default(),
            })
        })
    }
}

/// Opens it with ten bits if the codec and the card have them, and with eight
/// if not.
fn deepest<T>(
    codec: Codec,
    mut open: impl FnMut(bool) -> Result<T, Refused>,
) -> Result<T, Refused> {
    if codec != Codec::H264
        && let Ok(opened) = open(true)
    {
        return Ok(opened);
    }
    open(false)
}

const fn picture_format(deep: bool) -> vk::Format {
    if deep {
        vk::Format::G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16
    } else {
        vk::Format::G8_B8R8_2PLANE_420_UNORM
    }
}

impl Gear {
    #[allow(clippy::too_many_lines)] // one thing after another is made
    fn new(
        card: &Arc<Card>,
        codec: Codec,
        deep: bool,
        profile: &Profile,
        limits: &Limits,
        aim: Aim,
    ) -> Result<Self, Refused> {
        let Size { wide, high } = aim.size;
        let (least, most) = (limits.video.min_coded_extent, limits.video.max_coded_extent);
        if wide < least.width || high < least.height || wide > most.width || high > most.height {
            return Err(missing("this size"));
        }
        if limits.video.max_dpb_slots < SLOTS as u32
            || !limits
                .encode
                .rate_control_modes
                .contains(vk::VideoEncodeRateControlModeFlagsKHR::CBR)
        {
            return Err(missing("pictures it keeps"));
        }
        let mut things = Things::new(card.clone());
        let format_ = picture_format(deep);
        let extent = vk::Extent2D {
            width: wide,
            height: high,
        };
        let step = limits.video.picture_access_granularity;
        let whole = vk::Extent3D {
            width: wide.next_multiple_of(step.width.max(2)),
            height: high.next_multiple_of(step.height.max(2)),
            depth: 1,
        };
        let video = things.video(vk::VideoSessionCreateInfoKHR {
            queue_family_index: card.coder.1,
            video_profile: &raw const *profile.info,
            picture_format: format_,
            max_coded_extent: extent,
            reference_picture_format: format_,
            max_dpb_slots: SLOTS as u32,
            max_active_reference_pictures: 1,
            std_header_version: &raw const limits.video.std_header_version,
            ..Default::default()
        })?;
        let care = care(limits);
        let (headers, head) = match codec {
            Codec::H264 => h264::headers(&mut things, video, aim, &care)?,
            Codec::H265 => h265::headers(&mut things, video, aim, &care, deep, &limits.h265)?,
            Codec::Av1 => av1::headers(&mut things, video, aim, &care, deep)?,
        };

        let sample = if deep { 2 } else { 1 };
        let input = things.shared(
            aim.size.area() * 3 / 2 * sample,
            vk::BufferUsageFlags::TRANSFER_SRC,
            null(),
            false,
        )?;
        let families = [card.copier.1, card.coder.1];
        let image = |usage, layers, many| {
            let flags = format(card, profile, format_, usage)?;
            Ok::<_, Refused>(vk::ImageCreateInfo {
                next: profile.list(),
                flags,
                image_type: vk::ImageType::_2D,
                format: format_,
                extent: whole,
                mip_levels: 1,
                array_layers: layers,
                samples: vk::SampleCountFlags::_1,
                tiling: vk::ImageTiling::OPTIMAL,
                usage,
                sharing_mode: if many {
                    vk::SharingMode::CONCURRENT
                } else {
                    vk::SharingMode::EXCLUSIVE
                },
                queue_family_index_count: if many { 2 } else { 0 },
                queue_family_indices: families.as_ptr(),
                initial_layout: vk::ImageLayout::UNDEFINED,
                ..Default::default()
            })
        };
        let both = families[0] != families[1];
        let wish = image(
            vk::ImageUsageFlags::VIDEO_ENCODE_SRC_KHR | vk::ImageUsageFlags::TRANSFER_DST,
            1,
            both,
        )?;
        let (source, views) = things.images(&wish)?;
        let source = (source, views[0]);
        let wish = image(
            vk::ImageUsageFlags::VIDEO_ENCODE_DPB_KHR,
            SLOTS as u32,
            false,
        )?;
        let past = things.images(&wish)?;
        // A picture that stands for itself is never near its raw size.
        let room = (aim.size.area() * 3 / 2).max(1 << 18);
        let output = things.shared(
            room.next_multiple_of(limits.video.min_bitstream_buffer_size_alignment.max(1)),
            vk::BufferUsageFlags::VIDEO_ENCODE_DST_KHR,
            profile.list(),
            true,
        )?;
        let feedback = vk::QueryPoolVideoEncodeFeedbackCreateInfoKHR {
            next: (&raw const *profile.info).cast(),
            encode_feedback_flags: vk::VideoEncodeFeedbackFlagsKHR::BITSTREAM_BUFFER_OFFSET
                | vk::VideoEncodeFeedbackFlagsKHR::BITSTREAM_BYTES_WRITTEN,
            ..Default::default()
        };
        let query = things.query(vk::QueryPoolCreateInfo {
            next: (&raw const feedback).cast(),
            query_type: vk::QueryType::VIDEO_ENCODE_FEEDBACK_KHR,
            query_count: 1,
            ..Default::default()
        })?;
        Ok(Self {
            orders: things.orders()?,
            copied: things.signal()?,
            done: things.fence()?,
            things,
            video,
            headers,
            head,
            input,
            source,
            past,
            output,
            query,
            extent,
        })
    }

    /// Copies a picture to where the card reads it.
    ///
    /// # Safety
    /// The orders do not run.
    unsafe fn fill(&mut self, nv12: &[u8], deep: bool) {
        // SAFETY: mapped memory of this length, which only `&mut self` reaches
        // on our side, and which the card does not read, as the caller says.
        let to = unsafe { std::slice::from_raw_parts_mut(self.input.base, self.input.len) };
        if deep {
            for (to, from) in to.as_chunks_mut::<2>().0.iter_mut().zip(nv12) {
                *to = [0, *from];
            }
        } else {
            to[..nv12.len()].copy_from_slice(nv12);
        }
    }

    /// The orders that bring a picture into the card's memory.
    ///
    /// # Safety
    /// The orders do not run.
    unsafe fn copy(&self, size: Size) -> Result<(), Refused> {
        let calls = &self.things.card.calls;
        let orders = self.orders[0];
        let layers = |plane| vk::ImageSubresourceLayers {
            aspect_mask: plane,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        let extent = |by| vk::Extent3D {
            width: size.wide / by,
            height: size.high / by,
            depth: 1,
        };
        let sample = self.input.len as u64 / (size.area() * 3 / 2);
        let regions = [
            vk::BufferImageCopy {
                image_subresource: layers(vk::ImageAspectFlags::PLANE_0),
                image_extent: extent(1),
                ..Default::default()
            },
            vk::BufferImageCopy {
                buffer_offset: size.area() * sample,
                image_subresource: layers(vk::ImageAspectFlags::PLANE_1),
                image_extent: extent(2),
                ..Default::default()
            },
        ];
        // SAFETY: orders of this device that do not run, as the caller says;
        // the buffer holds both parts of the picture.
        unsafe {
            check("orders", (calls.begin)(orders, &raw const ONCE))?;
            self.barrier(
                orders,
                vk::ImageMemoryBarrier2 {
                    dst_stage_mask: vk::PipelineStageFlags2::COPY,
                    dst_access_mask: vk::AccessFlags2::TRANSFER_WRITE,
                    old_layout: vk::ImageLayout::UNDEFINED,
                    new_layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    image: self.source.0,
                    subresource_range: range(0, 1),
                    ..Default::default()
                },
            );
            (calls.copy)(
                orders,
                self.input.buffer,
                self.source.0,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                regions.len() as u32,
                regions.as_ptr(),
            );
            check("orders", (calls.end)(orders))
        }
    }

    /// # Safety
    /// `orders` are being written, and the barrier names a picture of ours.
    unsafe fn barrier(&self, orders: vk::CommandBuffer, barrier: vk::ImageMemoryBarrier2) {
        let barrier = vk::ImageMemoryBarrier2 {
            src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            ..barrier
        };
        let all = vk::DependencyInfo {
            image_memory_barrier_count: 1,
            image_memory_barriers: &raw const barrier,
            ..Default::default()
        };
        // SAFETY: as the caller says.
        unsafe { (self.things.card.calls.barrier)(orders, &raw const all) };
    }

    fn picture(&self, view: vk::ImageView) -> vk::VideoPictureResourceInfoKHR {
        vk::VideoPictureResourceInfoKHR {
            coded_extent: self.extent,
            image_view_binding: view,
            ..Default::default()
        }
    }
}

static ONCE: vk::CommandBufferBeginInfo = vk::CommandBufferBeginInfo {
    s_type: vk::StructureType::COMMAND_BUFFER_BEGIN_INFO,
    next: null(),
    flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT,
    inheritance_info: null(),
};

/// What goes with the order to make a picture.
struct Shot<'a> {
    film: &'a Film,
    /// The whole order, but for the codec's own part.
    info: vk::VideoEncodeInfoKHR,
    /// The places it is made from and put in.
    from: Option<vk::VideoReferenceSlotInfoKHR>,
    to: vk::VideoReferenceSlotInfoKHR,
}

impl Session {
    /// The orders that make a picture.
    ///
    /// # Safety
    /// The orders do not run.
    #[allow(clippy::too_many_lines)] // one order after another is written
    unsafe fn make(&mut self, film: &Film) -> Result<(), Refused> {
        let gear = &self.gear;
        let calls = &self.card.calls;
        let orders = gear.orders[1];
        // SAFETY: orders of this device that do not run, as the caller says.
        unsafe {
            check("orders", (calls.begin)(orders, &raw const ONCE))?;
            (calls.reset_query)(orders, gear.query, 0, 1);
            gear.barrier(
                orders,
                vk::ImageMemoryBarrier2 {
                    src_stage_mask: vk::PipelineStageFlags2::VIDEO_ENCODE_KHR,
                    dst_stage_mask: vk::PipelineStageFlags2::VIDEO_ENCODE_KHR,
                    dst_access_mask: vk::AccessFlags2::VIDEO_ENCODE_READ_KHR,
                    old_layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    new_layout: vk::ImageLayout::VIDEO_ENCODE_SRC_KHR,
                    image: gear.source.0,
                    subresource_range: range(0, 1),
                    ..Default::default()
                },
            );
            gear.barrier(
                orders,
                vk::ImageMemoryBarrier2 {
                    src_stage_mask: vk::PipelineStageFlags2::VIDEO_ENCODE_KHR,
                    src_access_mask: vk::AccessFlags2::VIDEO_ENCODE_WRITE_KHR,
                    dst_stage_mask: vk::PipelineStageFlags2::VIDEO_ENCODE_KHR,
                    dst_access_mask: vk::AccessFlags2::VIDEO_ENCODE_READ_KHR
                        | vk::AccessFlags2::VIDEO_ENCODE_WRITE_KHR,
                    old_layout: if self.told.is_none() {
                        vk::ImageLayout::UNDEFINED
                    } else {
                        vk::ImageLayout::VIDEO_ENCODE_DPB_KHR
                    },
                    new_layout: vk::ImageLayout::VIDEO_ENCODE_DPB_KHR,
                    image: gear.past.0,
                    subresource_range: range(0, SLOTS as u32),
                    ..Default::default()
                },
            );
        }

        let pictures: [_; SLOTS] = std::array::from_fn(|at| gear.picture(gear.past.1[at]));
        let place = |at: usize, known: bool| vk::VideoReferenceSlotInfoKHR {
            slot_index: if known { at as i32 } else { -1 },
            picture_resource: &raw const pictures[at],
            ..Default::default()
        };
        // All that hold something, and the one that will.
        let mut places: Vec<_> = (0..SLOTS)
            .filter(|at| film.old[*at].is_some() && *at != film.slot)
            .map(|at| place(at, true))
            .collect();
        places.push(place(film.slot, false));

        let told = self
            .told
            .map(|aim| Rate::new(self.codec, aim, &self.limits));
        let now = Rate::new(self.codec, self.aim, &self.limits);
        let begin = vk::VideoBeginCodingInfoKHR {
            next: told.as_ref().map_or(null(), |rate| rate.chain()),
            video_session: gear.video,
            video_session_parameters: gear.headers,
            reference_slot_count: places.len() as u32,
            reference_slots: places.as_ptr(),
            ..Default::default()
        };
        let quality = vk::VideoEncodeQualityLevelInfoKHR {
            next: now.chain().cast_mut(),
            ..care(&self.limits)
        };
        let mut control = vk::VideoCodingControlInfoKHR {
            next: now.chain(),
            flags: vk::VideoCodingControlFlagsKHR::ENCODE_RATE_CONTROL,
            ..Default::default()
        };
        if self.told.is_none() {
            control.next = (&raw const quality).cast();
            control.flags |= vk::VideoCodingControlFlagsKHR::RESET
                | vk::VideoCodingControlFlagsKHR::ENCODE_QUALITY_LEVEL;
        }
        let shot = Shot {
            film,
            info: vk::VideoEncodeInfoKHR {
                dst_buffer: gear.output.buffer,
                dst_buffer_range: gear.output.len as u64,
                src_picture_resource: gear.picture(gear.source.1),
                ..Default::default()
            },
            from: film.from.map(|at| place(at, true)),
            to: place(film.slot, true),
        };
        // SAFETY: as above, and everything the structures point to lives until
        // the orders are written.
        unsafe {
            (calls.begin_video)(orders, &raw const begin);
            if self.told != Some(self.aim) {
                (calls.control_video)(orders, &raw const control);
            }
            (calls.begin_query)(orders, gear.query, 0, vk::QueryControlFlags::empty());
            match self.codec {
                Codec::H264 => h264::encode(calls, orders, &shot),
                Codec::H265 => h265::encode(calls, orders, &shot),
                Codec::Av1 => av1::encode(calls, orders, &shot, self.aim.size),
            }
            (calls.end_query)(orders, gear.query, 0);
            let end = vk::VideoEndCodingInfoKHR::default();
            (calls.end_video)(orders, &raw const end);
            // To wait for the orders does not yet show us what they wrote.
            let seen = vk::MemoryBarrier2 {
                src_stage_mask: vk::PipelineStageFlags2::VIDEO_ENCODE_KHR,
                src_access_mask: vk::AccessFlags2::VIDEO_ENCODE_WRITE_KHR,
                dst_stage_mask: vk::PipelineStageFlags2::HOST,
                dst_access_mask: vk::AccessFlags2::HOST_READ,
                ..Default::default()
            };
            let all = vk::DependencyInfo {
                memory_barrier_count: 1,
                memory_barriers: &raw const seen,
                ..Default::default()
            };
            (calls.barrier)(orders, &raw const all);
            check("orders", (calls.end)(orders))?;
        }
        self.told = Some(self.aim);
        Ok(())
    }

    /// Has both queues do what was written down, and waits for it.
    fn run(&mut self) -> Result<(), Refused> {
        let gear = &self.gear;
        let calls = &self.card.calls;
        let lists = gear.orders.map(|orders| vk::CommandBufferSubmitInfo {
            command_buffer: orders,
            ..Default::default()
        });
        let signal = |stage| vk::SemaphoreSubmitInfo {
            semaphore: gear.copied,
            stage_mask: stage,
            ..Default::default()
        };
        let (copied, waits) = (
            signal(vk::PipelineStageFlags2::ALL_COMMANDS),
            signal(vk::PipelineStageFlags2::VIDEO_ENCODE_KHR),
        );
        let copy = vk::SubmitInfo2 {
            command_buffer_info_count: 1,
            command_buffer_infos: &raw const lists[0],
            signal_semaphore_info_count: 1,
            signal_semaphore_infos: &raw const copied,
            ..Default::default()
        };
        let code = vk::SubmitInfo2 {
            wait_semaphore_info_count: 1,
            wait_semaphore_infos: &raw const waits,
            command_buffer_info_count: 1,
            command_buffer_infos: &raw const lists[1],
            ..Default::default()
        };
        // SAFETY: queues, orders and signals of this device, which nobody else
        // uses; the orders are written and do not run.
        unsafe {
            check(
                "a picture",
                (calls.submit)(self.card.copier.0, 1, &raw const copy, vk::Fence::default()),
            )?;
            check(
                "a picture",
                (calls.submit)(self.card.coder.0, 1, &raw const code, gear.done),
            )?;
            check(
                "a coded picture",
                (calls.wait)(
                    self.card.device,
                    1,
                    &raw const gear.done,
                    vk::TRUE,
                    PATIENCE,
                ),
            )?;
            check(
                "a coded picture",
                (calls.reset_fence)(self.card.device, 1, &raw const gear.done),
            )
        }
    }

    /// What came out.
    fn take(&self, out: &mut Vec<u8>) -> Result<(), Refused> {
        let gear = &self.gear;
        // Where it begins, how long it is, and how it went.
        let mut answer = [0u32; 3];
        // SAFETY: room for the three numbers this kind of query answers.
        check("a coded picture", unsafe {
            (self.card.calls.answers)(
                self.card.device,
                gear.query,
                0,
                1,
                size_of_val(&answer),
                answer.as_mut_ptr().cast(),
                size_of_val(&answer) as u64,
                vk::QueryResultFlags::WITH_STATUS_KHR,
            )
        })?;
        let [from, len, how] = answer;
        // SAFETY: mapped memory of this length, which the card wrote, no longer
        // does and has shown us: `make` orders it, and `run` waited.
        let all = unsafe { std::slice::from_raw_parts(gear.output.base, gear.output.len) };
        let coded = all
            .get(from as usize..)
            .and_then(|rest| rest.get(..len as usize))
            .filter(|coded| !coded.is_empty() && how.cast_signed() > 0)
            .ok_or(Refused {
                what: "a coded picture",
                code: how.cast_signed(),
            })?;
        out.extend_from_slice(coded);
        Ok(())
    }
}

/// How carefully it looks. On AMD's chips the next step takes twice the time
/// in AV1 and gains nothing, and the one before loses a third of a decibel.
/// Vulkan wants the same one for the headers and for the pictures.
fn care(limits: &Limits) -> vk::VideoEncodeQualityLevelInfoKHR {
    vk::VideoEncodeQualityLevelInfoKHR {
        quality_level: limits.encode.max_quality_levels.saturating_sub(1).min(2),
        ..Default::default()
    }
}

/// The finest steps of AV1, of 255. Nobody sees finer ones, and what NVIDIA's
/// driver makes with fewer than nine is read by no decoder.
const FINEST: u32 = 16;

/// How much data there is, in the four parts that say so. They point to each
/// other, so they stay where they are.
struct Rate {
    info: vk::VideoEncodeRateControlInfoKHR,
    layer: vk::VideoEncodeRateControlLayerInfoKHR,
    h264: vk::VideoEncodeH264RateControlInfoKHR,
    h265: vk::VideoEncodeH265RateControlInfoKHR,
    av1: vk::VideoEncodeAV1RateControlInfoKHR,
    /// The codec's own part of the layer. NVIDIA's driver takes no orders
    /// without it, even if it says nothing.
    own: OwnLayer,
}

enum OwnLayer {
    H264(vk::VideoEncodeH264RateControlLayerInfoKHR),
    H265(vk::VideoEncodeH265RateControlLayerInfoKHR),
    Av1(vk::VideoEncodeAV1RateControlLayerInfoKHR),
}

impl Rate {
    fn new(codec: Codec, aim: Aim, limits: &Limits) -> Box<Self> {
        let rate = aim.rate.max(1);
        let room = (1500 / rate).max(1);
        let bits = u64::from(aim.bits).min(limits.encode.max_bitrate).max(1);
        let mut all = Box::new(Self {
            info: vk::VideoEncodeRateControlInfoKHR {
                rate_control_mode: vk::VideoEncodeRateControlModeFlagsKHR::CBR,
                layer_count: 1,
                virtual_buffer_size_in_ms: room,
                initial_virtual_buffer_size_in_ms: room,
                ..Default::default()
            },
            layer: vk::VideoEncodeRateControlLayerInfoKHR {
                average_bitrate: bits,
                max_bitrate: bits,
                frame_rate_numerator: rate,
                frame_rate_denominator: 1,
                ..Default::default()
            },
            h264: vk::VideoEncodeH264RateControlInfoKHR {
                flags: vk::VideoEncodeH264RateControlFlagsKHR::REGULAR_GOP
                    | vk::VideoEncodeH264RateControlFlagsKHR::REFERENCE_PATTERN_FLAT,
                gop_frame_count: u32::MAX,
                idr_period: u32::MAX,
                temporal_layer_count: 1,
                ..Default::default()
            },
            h265: vk::VideoEncodeH265RateControlInfoKHR {
                flags: vk::VideoEncodeH265RateControlFlagsKHR::REGULAR_GOP
                    | vk::VideoEncodeH265RateControlFlagsKHR::REFERENCE_PATTERN_FLAT,
                gop_frame_count: u32::MAX,
                idr_period: u32::MAX,
                sub_layer_count: 1,
                ..Default::default()
            },
            av1: vk::VideoEncodeAV1RateControlInfoKHR {
                flags: vk::VideoEncodeAV1RateControlFlagsKHR::VIDEO_ENCODE_AV1_RATE_CONTROL_REGULAR_GOP
                    | vk::VideoEncodeAV1RateControlFlagsKHR::VIDEO_ENCODE_AV1_RATE_CONTROL_REFERENCE_PATTERN_FLAT,
                gop_frame_count: u32::MAX,
                key_frame_period: u32::MAX,
                temporal_layer_count: 1,
                ..Default::default()
            },
            own: match codec {
                Codec::H264 => OwnLayer::H264(vk::VideoEncodeH264RateControlLayerInfoKHR::default()),
                Codec::H265 => OwnLayer::H265(vk::VideoEncodeH265RateControlLayerInfoKHR::default()),
                Codec::Av1 => {
                    let (least, most) = (limits.av1.min_q_index, limits.av1.max_q_index);
                    let finest = FINEST.max(least).min(most);
                    let finest = vk::VideoEncodeAV1QIndexKHR {
                        intra_q_index: finest,
                        predictive_q_index: finest,
                        bipredictive_q_index: finest,
                    };
                    OwnLayer::Av1(vk::VideoEncodeAV1RateControlLayerInfoKHR {
                        use_min_q_index: vk::TRUE,
                        min_q_index: finest,
                        ..Default::default()
                    })
                }
            },
        });
        all.layer.next = match &all.own {
            OwnLayer::H264(own) => (&raw const *own).cast(),
            OwnLayer::H265(own) => (&raw const *own).cast(),
            OwnLayer::Av1(own) => (&raw const *own).cast(),
        };
        all.info.layers = &raw const all.layer;
        all.info.next = match codec {
            Codec::H264 => (&raw const all.h264).cast(),
            Codec::H265 => (&raw const all.h265).cast(),
            Codec::Av1 => (&raw const all.av1).cast(),
        };
        all
    }

    fn chain(&self) -> *const c_void {
        (&raw const self.info).cast()
    }
}

/// The headers as the chip will write them: it may change what was asked for.
fn written(
    things: &Things,
    headers: vk::VideoSessionParametersKHR,
    next: *const c_void,
) -> Result<Vec<u8>, Refused> {
    let wish = vk::VideoEncodeSessionParametersGetInfoKHR {
        next,
        video_session_parameters: headers,
        ..Default::default()
    };
    let mut head = vec![0u8; 4096];
    let mut len = head.len();
    // SAFETY: headers of this device, and room for as many bytes as it says.
    check("these headers", unsafe {
        (things.card.calls.headers)(
            things.card.device,
            &raw const wish,
            null_mut(),
            &raw mut len,
            head.as_mut_ptr().cast(),
        )
    })?;
    head.truncate(len);
    Ok(head)
}

impl Coder for Session {
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused> {
        if nv12.len() as u64 != self.aim.size.area() * 3 / 2 {
            return Err(missing("another size"));
        }
        if std::mem::replace(&mut self.over, true) {
            return Err(missing("an encoder that still works"));
        }
        let film = self.slots.plan(how);
        // SAFETY: the picture before this one went well, or `over` were set,
        // and then `run` has waited for its orders: they do not run, and
        // nothing of this size's memory is in use.
        unsafe {
            self.gear.fill(nv12, self.deep);
            self.gear.copy(self.aim.size)?;
            self.make(&film)?;
        }
        self.run()?;
        if film.me.key {
            out.extend_from_slice(&self.gear.head);
        }
        self.take(out)?;
        self.over = false;
        Ok(Made {
            key: film.me.key,
            kept: film.me.kept,
            loose: film.loose,
        })
    }

    fn aim(&mut self, aim: Aim) -> Result<(), Refused> {
        if aim.size != self.aim.size {
            self.gear = Gear::new(
                &self.card,
                self.codec,
                self.deep,
                &self.profile,
                &self.limits,
                aim,
            )?;
            self.told = None;
            self.over = false;
            self.slots = Slots::default();
        }
        self.aim = aim;
        Ok(())
    }

    fn keeps(&self) -> u8 {
        KEPT as u8
    }
}

#[cfg(test)]
mod tests;
