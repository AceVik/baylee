//! What H.265 says of itself and of each picture.

use std::ptr::null;

// The codec's own names, which all begin with `StdVideo`.
#[allow(clippy::wildcard_imports)]
use vulkanalia_sys::{self as vk, video::*};

use super::{
    KEPT, SLOTS, Shot,
    device::{Calls, Things},
    written,
};
use crate::{encode::Refused, live::Aim};

/// The smallest level that has room for this, by the standard's Table A.8:
/// samples in a picture and in a second.
fn level(samples: u64, rate: u32) -> StdVideoH265LevelIdc {
    let every = samples * u64::from(rate);
    [
        (STD_VIDEO_H265_LEVEL_IDC_3_1, 983_040, 33_177_600),
        (STD_VIDEO_H265_LEVEL_IDC_4_0, 2_228_224, 66_846_720),
        (STD_VIDEO_H265_LEVEL_IDC_4_1, 2_228_224, 133_693_440),
        (STD_VIDEO_H265_LEVEL_IDC_5_0, 8_912_896, 267_386_880),
        (STD_VIDEO_H265_LEVEL_IDC_5_1, 8_912_896, 534_773_760),
    ]
    .into_iter()
    .find(|(_, most, fast)| samples <= *most && every <= *fast)
    .map_or(STD_VIDEO_H265_LEVEL_IDC_6_0, |(level, _, _)| level)
}

/// The largest block the chip has, as a power of two.
fn block(sizes: vk::VideoEncodeH265CtbSizeFlagsKHR) -> u32 {
    if sizes.contains(vk::VideoEncodeH265CtbSizeFlagsKHR::_64) {
        6
    } else if sizes.contains(vk::VideoEncodeH265CtbSizeFlagsKHR::_32) {
        5
    } else {
        4
    }
}

pub fn headers(
    things: &mut Things,
    video: vk::VideoSessionKHR,
    aim: Aim,
    care: &vk::VideoEncodeQualityLevelInfoKHR,
    deep: bool,
    limits: &vk::VideoEncodeH265CapabilitiesKHR,
) -> Result<(vk::VideoSessionParametersKHR, Vec<u8>), Refused> {
    let (wide, high) = (aim.size.wide, aim.size.high);
    // SAFETY: structures of numbers and addresses, for which zeros are fine.
    let (mut profile, mut memory, mut all, mut colours, mut sequence, mut picture): (
        StdVideoH265ProfileTierLevel,
        StdVideoH265DecPicBufMgr,
        StdVideoH265VideoParameterSet,
        StdVideoH265SequenceParameterSetVui,
        StdVideoH265SequenceParameterSet,
        StdVideoH265PictureParameterSet,
    ) = unsafe { std::mem::zeroed() };
    profile.flags.set_general_progressive_source_flag(1);
    profile.flags.set_general_frame_only_constraint_flag(1);
    profile.general_profile_idc = if deep {
        STD_VIDEO_H265_PROFILE_IDC_MAIN_10
    } else {
        STD_VIDEO_H265_PROFILE_IDC_MAIN
    };
    profile.general_level_idc = level(aim.size.area(), aim.rate);
    // Nobody waits for a later picture before showing one.
    memory.max_dec_pic_buffering_minus1[0] = KEPT as u8 + 1;
    all.flags.set_vps_temporal_id_nesting_flag(1);
    all.flags.set_vps_sub_layer_ordering_info_present_flag(1);
    all.pDecPicBufMgr = &raw const memory;
    all.pProfileTierLevel = &raw const profile;
    // BT.709 in limited range, by the numbers of the standards.
    colours.flags.set_video_signal_type_present_flag(1);
    colours.flags.set_colour_description_present_flag(1);
    colours.video_format = 5;
    colours.colour_primaries = 1;
    colours.transfer_characteristics = 1;
    colours.matrix_coeffs = 1;

    let (cut_wide, cut_high) = (wide.next_multiple_of(16), high.next_multiple_of(16));
    sequence.flags.set_sps_temporal_id_nesting_flag(1);
    sequence
        .flags
        .set_sps_sub_layer_ordering_info_present_flag(1);
    sequence.flags.set_amp_enabled_flag(1);
    sequence.flags.set_sample_adaptive_offset_enabled_flag(1);
    sequence.flags.set_strong_intra_smoothing_enabled_flag(1);
    sequence.flags.set_vui_parameters_present_flag(1);
    sequence.chroma_format_idc = STD_VIDEO_H265_CHROMA_FORMAT_IDC_420;
    sequence.pic_width_in_luma_samples = cut_wide;
    sequence.pic_height_in_luma_samples = cut_high;
    if (cut_wide, cut_high) != (wide, high) {
        sequence.flags.set_conformance_window_flag(1);
        sequence.conf_win_right_offset = (cut_wide - wide) / 2;
        sequence.conf_win_bottom_offset = (cut_high - high) / 2;
    }
    if deep {
        sequence.bit_depth_luma_minus8 = 2;
        sequence.bit_depth_chroma_minus8 = 2;
    }
    sequence.log2_max_pic_order_cnt_lsb_minus4 = 12;
    let block = block(limits.ctb_sizes);
    sequence.log2_diff_max_min_luma_coding_block_size = (block - 3) as u8;
    // Blocks of 4 to 32 are transformed at once.
    sequence.log2_diff_max_min_luma_transform_block_size = (block.min(5) - 2) as u8;
    sequence.max_transform_hierarchy_depth_inter = (block - 2).min(4) as u8;
    sequence.max_transform_hierarchy_depth_intra = (block - 2).min(4) as u8;
    sequence.pProfileTierLevel = &raw const profile;
    sequence.pDecPicBufMgr = &raw const memory;
    sequence.pSequenceParameterSetVui = &raw const colours;
    picture.flags.set_cu_qp_delta_enabled_flag(1);
    picture
        .flags
        .set_pps_loop_filter_across_slices_enabled_flag(1);

    let add = vk::VideoEncodeH265SessionParametersAddInfoKHR {
        std_vps_count: 1,
        std_vp_ss: &raw const all,
        std_sps_count: 1,
        std_sp_ss: &raw const sequence,
        std_pps_count: 1,
        std_pp_ss: &raw const picture,
        ..Default::default()
    };
    let own = vk::VideoEncodeH265SessionParametersCreateInfoKHR {
        next: (&raw const *care).cast(),
        max_std_vps_count: 1,
        max_std_sps_count: 1,
        max_std_pps_count: 1,
        parameters_add_info: &raw const add,
        ..Default::default()
    };
    let headers = things.headers(vk::VideoSessionParametersCreateInfoKHR {
        next: (&raw const own).cast(),
        video_session: video,
        ..Default::default()
    })?;
    let which = vk::VideoEncodeH265SessionParametersGetInfoKHR {
        write_std_vps: vk::TRUE,
        write_std_sps: vk::TRUE,
        write_std_pps: vk::TRUE,
        ..Default::default()
    };
    let head = written(things, headers, (&raw const which).cast())?;
    Ok((headers, head))
}

/// # Safety
/// The orders are being written, between the beginning and the end of a
/// stream's.
pub unsafe fn encode(calls: &Calls, orders: vk::CommandBuffer, shot: &Shot<'_>) {
    let film = shot.film;
    let me = film.me;
    // SAFETY: structures of numbers and addresses, for which zeros are fine.
    let (mut info, mut lists, mut needed, mut slice): (
        StdVideoEncodeH265PictureInfo,
        StdVideoEncodeH265ReferenceListsInfo,
        StdVideoH265ShortTermRefPicSet,
        StdVideoEncodeH265SliceSegmentHeader,
    ) = unsafe { std::mem::zeroed() };
    let kind = |key| {
        if key {
            STD_VIDEO_H265_PICTURE_TYPE_IDR
        } else {
            STD_VIDEO_H265_PICTURE_TYPE_P
        }
    };
    info.flags.set_is_reference((!film.loose).into());
    info.flags.set_IrapPicFlag(me.key.into());
    info.flags.set_pic_output_flag(1);
    info.pic_type = kind(me.key);
    info.PicOrderCntVal = me.order.cast_signed();
    lists.RefPicList0 = [STD_VIDEO_H265_NO_REFERENCE_PICTURE as u8; 15];
    lists.RefPicList1 = lists.RefPicList0;
    if let Some(at) = film.from {
        lists.RefPicList0[0] = at as u8;
    }
    info.pRefLists = &raw const lists;

    // Every picture names all that is still needed after it, the latest
    // first. One that is lost is never named again.
    let mut olds: Vec<_> = (0..SLOTS)
        .filter_map(|at| film.old[at].map(|old| (old.order, film.from == Some(at))))
        .collect();
    olds.sort_unstable_by_key(|(order, _)| std::cmp::Reverse(*order));
    let mut last = me.order;
    for (at, (order, used)) in olds.iter().enumerate() {
        needed.delta_poc_s0_minus1[at] = (last - order - 1) as u16;
        needed.used_by_curr_pic_s0_flag |= u16::from(*used) << at;
        last = *order;
    }
    needed.num_negative_pics = olds.len() as u8;
    if !me.key {
        info.pShortTermRefPicSet = &raw const needed;
    }

    slice.flags.set_first_slice_segment_in_pic_flag(1);
    slice.flags.set_slice_sao_luma_flag(1);
    slice.flags.set_slice_sao_chroma_flag(1);
    slice
        .flags
        .set_slice_loop_filter_across_slices_enabled_flag(1);
    slice.slice_type = if me.key {
        STD_VIDEO_H265_SLICE_TYPE_I
    } else {
        STD_VIDEO_H265_SLICE_TYPE_P
    };
    slice.MaxNumMergeCand = 5;

    let known = |old: Option<super::Old>| {
        // SAFETY: as above.
        let mut info: StdVideoEncodeH265ReferenceInfo = unsafe { std::mem::zeroed() };
        if let Some(old) = old {
            info.pic_type = kind(old.key);
            info.PicOrderCntVal = old.order.cast_signed();
        }
        info
    };
    let mut olds: [_; SLOTS] = film.old.map(known);
    olds[film.slot] = known(Some(me));
    let parts: [_; SLOTS] = std::array::from_fn(|at| vk::VideoEncodeH265DpbSlotInfoKHR {
        std_reference_info: &raw const olds[at],
        ..Default::default()
    });
    let named = |slot: vk::VideoReferenceSlotInfoKHR| vk::VideoReferenceSlotInfoKHR {
        next: (&raw const parts[slot.slot_index as usize]).cast(),
        ..slot
    };
    let (from, to) = (shot.from.map(named), named(shot.to));
    let slices = vk::VideoEncodeH265NaluSliceSegmentInfoKHR {
        std_slice_segment_header: &raw const slice,
        ..Default::default()
    };
    let own = vk::VideoEncodeH265PictureInfoKHR {
        nalu_slice_segment_entry_count: 1,
        nalu_slice_segment_entries: &raw const slices,
        std_picture_info: &raw const info,
        ..Default::default()
    };
    let info = vk::VideoEncodeInfoKHR {
        next: (&raw const own).cast(),
        // A loose one too: without a place for it the chip spoils the picture
        // that the next one is made from.
        setup_reference_slot: &raw const to,
        reference_slot_count: from.is_some().into(),
        reference_slots: from.as_ref().map_or(null(), |from| &raw const *from),
        ..shot.info
    };
    // SAFETY: as the caller says; all parts live until it returns.
    unsafe { (calls.encode)(orders, &raw const info) };
}
