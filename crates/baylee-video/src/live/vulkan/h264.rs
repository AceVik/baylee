//! What H.264 says of itself and of each picture.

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

/// Steps of sixteen of its numbers that say which picture is which.
const COUNTS: u32 = 1 << 16;

/// The smallest level that has room for this, by the standard's Table A-1:
/// blocks of sixteen in a picture and in a second.
fn level(wide: u32, high: u32, rate: u32) -> StdVideoH264LevelIdc {
    let blocks = wide.div_ceil(16) * high.div_ceil(16);
    let every = blocks * rate;
    [
        (STD_VIDEO_H264_LEVEL_IDC_3_1, 3_600, 108_000),
        (STD_VIDEO_H264_LEVEL_IDC_4_1, 8_192, 245_760),
        (STD_VIDEO_H264_LEVEL_IDC_4_2, 8_704, 522_240),
        (STD_VIDEO_H264_LEVEL_IDC_5_1, 36_864, 983_040),
        (STD_VIDEO_H264_LEVEL_IDC_5_2, 36_864, 2_073_600),
    ]
    .into_iter()
    .find(|(_, most, fast)| blocks <= *most && every <= *fast)
    .map_or(STD_VIDEO_H264_LEVEL_IDC_6_0, |(level, _, _)| level)
}

pub fn headers(
    things: &mut Things,
    video: vk::VideoSessionKHR,
    aim: Aim,
    care: &vk::VideoEncodeQualityLevelInfoKHR,
) -> Result<(vk::VideoSessionParametersKHR, Vec<u8>), Refused> {
    let (wide, high) = (aim.size.wide, aim.size.high);
    // SAFETY: structures of numbers and addresses, for which zeros are fine.
    let (mut colours, mut sequence, mut picture): (
        StdVideoH264SequenceParameterSetVui,
        StdVideoH264SequenceParameterSet,
        StdVideoH264PictureParameterSet,
    ) = unsafe { std::mem::zeroed() };
    // BT.709 in limited range, by the numbers of the standards.
    colours.flags.set_video_signal_type_present_flag(1);
    colours.flags.set_color_description_present_flag(1);
    colours.video_format = 5;
    colours.colour_primaries = 1;
    colours.transfer_characteristics = 1;
    colours.matrix_coefficients = 1;
    // Nobody waits for a later picture before showing one.
    colours.flags.set_bitstream_restriction_flag(1);
    colours.max_num_reorder_frames = 0;
    colours.max_dec_frame_buffering = KEPT as u8 + 1;

    let (cut_wide, cut_high) = (wide.next_multiple_of(16), high.next_multiple_of(16));
    sequence.profile_idc = STD_VIDEO_H264_PROFILE_IDC_HIGH;
    sequence.level_idc = level(wide, high, aim.rate);
    sequence.chroma_format_idc = STD_VIDEO_H264_CHROMA_FORMAT_IDC_420;
    sequence.flags.set_direct_8x8_inference_flag(1);
    sequence.flags.set_frame_mbs_only_flag(1);
    // A lost one may not trouble a decoder.
    sequence.flags.set_gaps_in_frame_num_value_allowed_flag(1);
    sequence.flags.set_vui_parameters_present_flag(1);
    sequence.log2_max_frame_num_minus4 = 12;
    sequence.pic_order_cnt_type = STD_VIDEO_H264_POC_TYPE_0;
    sequence.log2_max_pic_order_cnt_lsb_minus4 = 12;
    sequence.max_num_ref_frames = KEPT as u8 + 1;
    sequence.pic_width_in_mbs_minus1 = cut_wide / 16 - 1;
    sequence.pic_height_in_map_units_minus1 = cut_high / 16 - 1;
    if (cut_wide, cut_high) != (wide, high) {
        sequence.flags.set_frame_cropping_flag(1);
        sequence.frame_crop_right_offset = (cut_wide - wide) / 2;
        sequence.frame_crop_bottom_offset = (cut_high - high) / 2;
    }
    sequence.pSequenceParameterSetVui = &raw const colours;
    picture.flags.set_transform_8x8_mode_flag(1);
    picture.flags.set_entropy_coding_mode_flag(1);
    picture.flags.set_deblocking_filter_control_present_flag(1);

    let add = vk::VideoEncodeH264SessionParametersAddInfoKHR {
        std_sps_count: 1,
        std_sp_ss: &raw const sequence,
        std_pps_count: 1,
        std_pp_ss: &raw const picture,
        ..Default::default()
    };
    let own = vk::VideoEncodeH264SessionParametersCreateInfoKHR {
        next: (&raw const *care).cast(),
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
    let which = vk::VideoEncodeH264SessionParametersGetInfoKHR {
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
#[allow(clippy::too_many_lines)] // one order, field after field
pub unsafe fn encode(calls: &Calls, orders: vk::CommandBuffer, shot: &Shot<'_>) {
    let film = shot.film;
    let me = film.me;
    // SAFETY: structures of numbers and addresses, for which zeros are fine.
    let (mut info, mut lists, mut slice): (
        StdVideoEncodeH264PictureInfo,
        StdVideoEncodeH264ReferenceListsInfo,
        StdVideoEncodeH264SliceHeader,
    ) = unsafe { std::mem::zeroed() };
    let number = |count: u32| count % COUNTS;
    let kind = if me.key {
        STD_VIDEO_H264_PICTURE_TYPE_IDR
    } else {
        STD_VIDEO_H264_PICTURE_TYPE_P
    };
    info.flags.set_IdrPicFlag(me.key.into());
    info.flags.set_is_reference((!film.loose).into());
    info.primary_pic_type = kind;
    info.frame_num = number(me.count);
    info.PicOrderCnt = (me.order * 2).cast_signed();
    lists.RefPicList0 = [STD_VIDEO_H264_NO_REFERENCE_PICTURE as u8; 32];
    lists.RefPicList1 = lists.RefPicList0;

    // Which one it is made from is said outright: the usual order would put a
    // later one first, which may be lost.
    let from = film.from.and_then(|at| film.old[at].map(|old| (at, old)));
    let mut order = [StdVideoEncodeH264RefListModEntry {
        modification_of_pic_nums_idc: STD_VIDEO_H264_MODIFICATION_OF_PIC_NUMS_IDC_END,
        abs_diff_pic_num_minus1: 0,
        long_term_pic_num: 0,
    }; 2];
    if let Some((at, old)) = from {
        lists.RefPicList0[0] = at as u8;
        lists.flags.set_ref_pic_list_modification_flag_l0(1);
        if let Some(place) = old.kept {
            order[0].modification_of_pic_nums_idc =
                STD_VIDEO_H264_MODIFICATION_OF_PIC_NUMS_IDC_LONG_TERM;
            order[0].long_term_pic_num = place.into();
        } else {
            order[0].modification_of_pic_nums_idc =
                STD_VIDEO_H264_MODIFICATION_OF_PIC_NUMS_IDC_SHORT_TERM_SUBTRACT;
            order[0].abs_diff_pic_num_minus1 = (me.count - old.count - 1) as u16;
        }
        lists.refList0ModOpCount = order.len() as u8;
        lists.pRefList0ModOperations = order.as_ptr();
    }
    // One that is kept lies in a place of its own, where later ones do not
    // push it out.
    let plain = StdVideoEncodeH264RefPicMarkingEntry {
        memory_management_control_operation: STD_VIDEO_H264_MEM_MGMT_CONTROL_OP_END,
        difference_of_pic_nums_minus1: 0,
        long_term_pic_num: 0,
        long_term_frame_idx: 0,
        max_long_term_frame_idx_plus1: 0,
    };
    let mut marks = [plain; 4];
    if let Some(place) = me.kept.filter(|_| !film.loose) {
        if me.key {
            info.flags.set_long_term_reference_flag(1);
        } else {
            info.flags.set_adaptive_ref_pic_marking_mode_flag(1);
            marks[0].memory_management_control_operation =
                STD_VIDEO_H264_MEM_MGMT_CONTROL_OP_SET_MAX_LONG_TERM_INDEX;
            marks[0].max_long_term_frame_idx_plus1 = KEPT as u16;
            marks[1].memory_management_control_operation =
                STD_VIDEO_H264_MEM_MGMT_CONTROL_OP_MARK_CURRENT_AS_LONG_TERM;
            marks[1].long_term_frame_idx = place.into();
            // The last order is to end, and the one before to drop another.
            let mut many = 3;
            if let Some(count) = film.drop {
                marks[2].memory_management_control_operation =
                    STD_VIDEO_H264_MEM_MGMT_CONTROL_OP_UNMARK_SHORT_TERM;
                marks[2].difference_of_pic_nums_minus1 = (me.count - count - 1) as u16;
                many = 4;
            }
            lists.refPicMarkingOpCount = many;
            lists.pRefPicMarkingOperations = marks.as_ptr();
        }
    }
    info.pRefLists = &raw const lists;
    slice.slice_type = if me.key {
        STD_VIDEO_H264_SLICE_TYPE_I
    } else {
        STD_VIDEO_H264_SLICE_TYPE_P
    };

    // What is known of each place.
    let known = |old: Option<super::Old>| {
        // SAFETY: as above.
        let mut info: StdVideoEncodeH264ReferenceInfo = unsafe { std::mem::zeroed() };
        if let Some(old) = old {
            info.primary_pic_type = if old.key {
                STD_VIDEO_H264_PICTURE_TYPE_IDR
            } else {
                STD_VIDEO_H264_PICTURE_TYPE_P
            };
            info.FrameNum = number(old.count);
            info.PicOrderCnt = (old.order * 2).cast_signed();
            if let Some(place) = old.kept {
                info.flags.set_used_for_long_term_reference(1);
                info.long_term_frame_idx = place.into();
                info.long_term_pic_num = place.into();
            }
        }
        info
    };
    let mut olds: [_; SLOTS] = film.old.map(known);
    olds[film.slot] = known(Some(me));
    let parts: [_; SLOTS] = std::array::from_fn(|at| vk::VideoEncodeH264DpbSlotInfoKHR {
        std_reference_info: &raw const olds[at],
        ..Default::default()
    });
    let named = |slot: vk::VideoReferenceSlotInfoKHR| vk::VideoReferenceSlotInfoKHR {
        next: (&raw const parts[slot.slot_index as usize]).cast(),
        ..slot
    };
    let (from, to) = (shot.from.map(named), named(shot.to));
    let slices = vk::VideoEncodeH264NaluSliceInfoKHR {
        std_slice_header: &raw const slice,
        ..Default::default()
    };
    let own = vk::VideoEncodeH264PictureInfoKHR {
        nalu_slice_entry_count: 1,
        nalu_slice_entries: &raw const slices,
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
