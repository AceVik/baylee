use super::*;

const AIM: Aim = Aim {
    size: Size {
        wide: 640,
        high: 384,
    },
    rate: 30,
    bits: 900_000,
};

/// How many bits there may be is said in parts that point to each other. The
/// codec's own are both there, and none asks for more than the chip has.
#[test]
fn every_part_of_the_rate_is_said() {
    use vk::StructureType as Kind;
    let mut limits = Limits::default();
    limits.encode.max_bitrate = 700_000;
    limits.av1.max_q_index = 255;
    for (codec, own, layer) in [
        (
            Codec::H264,
            Kind::VIDEO_ENCODE_H264_RATE_CONTROL_INFO_KHR,
            Kind::VIDEO_ENCODE_H264_RATE_CONTROL_LAYER_INFO_KHR,
        ),
        (
            Codec::H265,
            Kind::VIDEO_ENCODE_H265_RATE_CONTROL_INFO_KHR,
            Kind::VIDEO_ENCODE_H265_RATE_CONTROL_LAYER_INFO_KHR,
        ),
        (
            Codec::Av1,
            Kind::VIDEO_ENCODE_AV1_RATE_CONTROL_INFO_KHR,
            Kind::VIDEO_ENCODE_AV1_RATE_CONTROL_LAYER_INFO_KHR,
        ),
    ] {
        let rate = Rate::new(codec, AIM, &limits);
        // SAFETY: each part is in `rate`, and begins with its kind.
        let kind = |next: *const c_void| unsafe { *next.cast::<Kind>() };
        assert_eq!(kind(rate.chain()), Kind::VIDEO_ENCODE_RATE_CONTROL_INFO_KHR);
        assert_eq!(kind(rate.info.next), own);
        assert_eq!(rate.info.layers, &raw const rate.layer);
        assert_eq!(kind(rate.layer.next), layer);
        assert_eq!(rate.layer.average_bitrate, 700_000);
        assert_eq!(rate.layer.max_bitrate, 700_000);
        if let OwnLayer::Av1(own) = &rate.own {
            assert_eq!(own.use_min_q_index, vk::TRUE);
            assert_eq!(own.min_q_index.intra_q_index, FINEST);
            assert_eq!(own.min_q_index.predictive_q_index, FINEST);
        }
    }
    // A chip that has no such steps gets its own nearest ones.
    for (least, most, finest) in [(20, 255, 20), (0, 9, 9)] {
        (limits.av1.min_q_index, limits.av1.max_q_index) = (least, most);
        let rate = Rate::new(Codec::Av1, AIM, &limits);
        let OwnLayer::Av1(own) = &rate.own else {
            panic!("the layer of another codec");
        };
        assert_eq!(own.min_q_index.intra_q_index, finest);
    }
}

/// Whoever refuses ten bits is asked for eight, at whatever it refuses them.
#[test]
fn eight_bits_come_after_ten() {
    let refused = missing("ten bits");
    for codec in [Codec::Av1, Codec::H265, Codec::H264] {
        let mut asked = Vec::new();
        let opened = deepest(codec, |deep| {
            asked.push(deep);
            if deep { Err(refused) } else { Ok(deep) }
        });
        assert_eq!(opened, Ok(false));
        assert_eq!(asked.len(), if codec == Codec::H264 { 1 } else { 2 });
        let opened = deepest(codec, Ok);
        assert_eq!(opened, Ok(codec != Codec::H264));
        assert_eq!(deepest(codec, |_| Err::<(), _>(refused)), Err(refused));
    }
}

/// After a picture that went wrong its orders may still run, so nothing more
/// is made with what they use. Another size has its own.
#[test]
fn nothing_follows_a_picture_that_went_wrong() {
    if crate::alone("live::vulkan::tests::nothing_follows_a_picture_that_went_wrong") {
        return;
    }
    let Ok(mut session) = Session::open(Codec::H264, AIM) else {
        return;
    };
    let code = |session: &mut Session, size: Size| {
        let nv12 = vec![90; size.area() as usize * 3 / 2];
        session.code(&nv12, How::default(), &mut Vec::new())
    };
    assert!(code(&mut session, AIM.size).is_ok());
    session.over = true;
    assert!(code(&mut session, AIM.size).is_err());
    assert!(code(&mut session, AIM.size).is_err());
    let size = Size::new(448, 256).unwrap();
    session.aim(Aim { size, ..AIM }).unwrap();
    assert!(code(&mut session, size).is_ok());
}
