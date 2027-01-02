//! What AV1 says of itself and of each picture.

use std::ptr::null;

// The codec's own names, which all begin with `StdVideo`.
#[allow(clippy::wildcard_imports)]
use vulkanalia_sys::{self as vk, video::*};

use super::{
    KEPT, SLOTS, Shot,
    device::{Calls, Things},
    written,
};
use crate::{Size, encode::Refused, live::Aim};

/// Where the last picture lies among the eight a decoder has. Those that are
/// kept lie behind it.
const LAST: u8 = 0;

pub fn headers(
    things: &mut Things,
    video: vk::VideoSessionKHR,
    aim: Aim,
    care: &vk::VideoEncodeQualityLevelInfoKHR,
    deep: bool,
) -> Result<(vk::VideoSessionParametersKHR, Vec<u8>), Refused> {
    // SAFETY: structures of numbers and addresses, for which zeros are fine.
    let (mut colours, mut sequence, mut point): (
        StdVideoAV1ColorConfig,
        StdVideoAV1SequenceHeader,
        StdVideoEncodeAV1OperatingPointInfo,
    ) = unsafe { std::mem::zeroed() };
    // BT.709 in limited range.
    colours.flags.set_color_description_present_flag(1);
    colours.BitDepth = if deep { 10 } else { 8 };
    colours.subsampling_x = 1;
    colours.subsampling_y = 1;
    colours.color_primaries = STD_VIDEO_AV1_COLOR_PRIMARIES_BT_709;
    colours.transfer_characteristics = STD_VIDEO_AV1_TRANSFER_CHARACTERISTICS_BT_709;
    colours.matrix_coefficients = STD_VIDEO_AV1_MATRIX_COEFFICIENTS_BT_709;
    sequence.flags.set_enable_order_hint(1);
    sequence.flags.set_enable_cdef(1);
    sequence.seq_profile = STD_VIDEO_AV1_PROFILE_MAIN;
    sequence.frame_width_bits_minus_1 = 15;
    sequence.frame_height_bits_minus_1 = 15;
    sequence.max_frame_width_minus_1 = (aim.size.wide - 1) as u16;
    sequence.max_frame_height_minus_1 = (aim.size.high - 1) as u16;
    sequence.order_hint_bits_minus_1 = 7;
    sequence.seq_force_integer_mv = STD_VIDEO_AV1_SELECT_INTEGER_MV as u8;
    sequence.seq_force_screen_content_tools = STD_VIDEO_AV1_SELECT_SCREEN_CONTENT_TOOLS as u8;
    sequence.pColorConfig = &raw const colours;
    point.seq_level_idx = level(aim.size, aim.rate);

    let own = vk::VideoEncodeAV1SessionParametersCreateInfoKHR {
        next: (&raw const *care).cast(),
        std_sequence_header: &raw const sequence,
        std_operating_point_count: 1,
        std_operating_points: &raw const point,
        ..Default::default()
    };
    let headers = things.headers(vk::VideoSessionParametersCreateInfoKHR {
        next: (&raw const own).cast(),
        video_session: video,
        ..Default::default()
    })?;
    let head = written(things, headers, null())?;
    Ok((headers, head))
}

/// The smallest level that has room for this, by the standard's Annex A.3:
/// samples in a picture and shown in a second. Its number is the one in the
/// stream.
fn level(size: Size, rate: u32) -> u8 {
    let samples = size.area();
    let every = samples * u64::from(rate);
    [
        (5, 1_065_024, 31_950_720),
        (8, 2_359_296, 70_778_880),
        (9, 2_359_296, 141_557_760),
        (12, 8_912_896, 267_386_880),
        (13, 8_912_896, 534_773_760),
    ]
    .into_iter()
    .find(|(_, most, fast)| samples <= *most && every <= *fast)
    .map_or(16, |(level, _, _)| level)
}

/// # Safety
/// The orders are being written, between the beginning and the end of a
/// stream's.
#[allow(clippy::too_many_lines)] // one order, field after field
pub unsafe fn encode(calls: &Calls, orders: vk::CommandBuffer, shot: &Shot<'_>, size: Size) {
    let film = shot.film;
    let me = film.me;
    // SAFETY: structures of numbers and addresses, for which zeros are fine.
    let (mut info, mut tiles, mut steps, mut edges, mut ringing, mut repair): (
        StdVideoEncodeAV1PictureInfo,
        StdVideoAV1TileInfo,
        StdVideoAV1Quantization,
        StdVideoAV1LoopFilter,
        StdVideoAV1CDEF,
        StdVideoAV1LoopRestoration,
    ) = unsafe { std::mem::zeroed() };
    let kind = |key| {
        if key {
            STD_VIDEO_AV1_FRAME_TYPE_KEY
        } else {
            STD_VIDEO_AV1_FRAME_TYPE_INTER
        }
    };
    let hint = |order: u32| order as u8;
    tiles.flags.set_uniform_tile_spacing_flag(1);
    tiles.TileCols = 1;
    tiles.TileRows = 1;
    steps.base_q_idx = 128;
    edges.loop_filter_ref_deltas = [1, 0, 0, 0, -1, 0, -1, -1];
    ringing.cdef_damping_minus_3 = 0;
    repair.FrameRestorationType = [STD_VIDEO_AV1_FRAME_RESTORATION_TYPE_NONE; 3];

    info.flags.set_error_resilient_mode(me.key.into());
    info.flags.set_show_frame(1);
    info.flags.set_showable_frame((!me.key).into());
    info.frame_type = kind(me.key);
    info.order_hint = hint(me.order);
    info.render_width_minus_1 = (size.wide - 1) as u16;
    info.render_height_minus_1 = (size.high - 1) as u16;
    info.interpolation_filter = STD_VIDEO_AV1_INTERPOLATION_FILTER_EIGHTTAP;
    info.TxMode = STD_VIDEO_AV1_TX_MODE_SELECT;
    // Where it goes, among the eight.
    let kept = me.kept.map_or(0, |place| 1 << (LAST + 1 + place));
    info.refresh_frame_flags = match (me.key, film.loose) {
        (true, _) => 0xff,
        (_, true) => 0,
        _ => 1 << LAST | kept,
    };
    let from = film.from.and_then(|at| film.old[at].map(|old| (at, old)));
    // All seven names stand for the one it is made from, and what the last
    // one learned of its statistics comes from that one too.
    let place = from.map_or(LAST, |(_, old)| match old.kept {
        Some(place) => LAST + 1 + place,
        None => LAST,
    });
    info.ref_frame_idx = [place.cast_signed(); 7];
    info.primary_ref_frame = if me.key {
        STD_VIDEO_AV1_PRIMARY_REF_NONE as u8
    } else {
        0
    };
    for old in film.old.iter().flatten() {
        if let Some(place) = old.kept {
            info.ref_order_hint[usize::from(LAST + 1 + place)] = hint(old.order);
        }
    }
    info.pTileInfo = &raw const tiles;
    info.pQuantization = &raw const steps;
    info.pLoopFilter = &raw const edges;
    info.pCDEF = &raw const ringing;
    info.pLoopRestoration = &raw const repair;

    let known = |old: Option<super::Old>| {
        // SAFETY: as above.
        let mut info: StdVideoEncodeAV1ReferenceInfo = unsafe { std::mem::zeroed() };
        if let Some(old) = old {
            info.frame_type = kind(old.key);
            info.OrderHint = hint(old.order);
        }
        info
    };
    let mut olds: [_; SLOTS] = film.old.map(known);
    olds[film.slot] = known(Some(me));
    let parts: [_; SLOTS] = std::array::from_fn(|at| vk::VideoEncodeAV1DpbSlotInfoKHR {
        std_reference_info: &raw const olds[at],
        ..Default::default()
    });
    let named = |slot: vk::VideoReferenceSlotInfoKHR| vk::VideoReferenceSlotInfoKHR {
        next: (&raw const parts[slot.slot_index as usize]).cast(),
        ..slot
    };
    let (from, to) = (shot.from.map(named), named(shot.to));
    let mut own = vk::VideoEncodeAV1PictureInfoKHR {
        prediction_mode: if me.key {
            vk::VideoEncodeAV1PredictionModeKHR::VIDEO_ENCODE_AV1_PREDICTION_MODE_INTRA_ONLY
        } else {
            vk::VideoEncodeAV1PredictionModeKHR::VIDEO_ENCODE_AV1_PREDICTION_MODE_SINGLE_REFERENCE
        },
        rate_control_group: if me.key {
            vk::VideoEncodeAV1RateControlGroupKHR::VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_INTRA
        } else {
            vk::VideoEncodeAV1RateControlGroupKHR::VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_PREDICTIVE
        },
        std_picture_info: &raw const info,
        ..Default::default()
    };
    own.reference_name_slot_indices = from.as_ref().map_or([-1; 7], |from| [from.slot_index; 7]);
    let info = vk::VideoEncodeInfoKHR {
        next: (&raw const own).cast(),
        // A loose one too: the chip leaves there what the next ones learn of
        // its statistics, and spoils theirs if there is no such place.
        setup_reference_slot: &raw const to,
        reference_slot_count: from.is_some().into(),
        reference_slots: from.as_ref().map_or(null(), |from| &raw const *from),
        ..shot.info
    };
    // SAFETY: as the caller says; all parts live until it returns.
    unsafe { (calls.encode)(orders, &raw const info) };
}

const _: () = assert!(KEPT + 1 < 8);
