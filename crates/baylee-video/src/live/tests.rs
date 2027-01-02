use std::collections::VecDeque;

use super::{
    mark::{Had, Mark, Sent, Verdict},
    *,
};
use crate::{
    Movie, Planes, Setup, Video,
    decode::{Maker, Reader, tests::apart},
    encode::{self, tests::picture},
    file::Picture,
};

/// The same picture as a camera gives it.
fn nv12(size: Size, at: u32) -> Vec<u8> {
    let mut planes = picture(size, at);
    let samples = planes.samples_mut().iter();
    samples.map(|sample| (sample >> 8) as u8).collect()
}

/// What one picture came to.
struct Sample {
    at: u32,
    made: Made,
    coded: Vec<u8>,
}

/// A call of so many pictures over a line that loses some. What could be
/// shown, and everything that was made.
fn call(coder: &mut dyn Coder, codec: Codec, aim: Aim, mends: bool) -> (Vec<Sample>, Vec<Made>) {
    const TRIP: u32 = 4;
    let (mut sent, mut had) = (Sent::new(coder.keeps()), Had::new(mends));
    let (mut words, mut asked) = (VecDeque::new(), 0);
    let (mut shown, mut all) = (Vec::new(), Vec::new());
    for at in 0..120 {
        while let Some((_, said, asks)) = words.pop_front_if(|(due, _, _)| *due <= at) {
            sent.arrived(said);
            if asks {
                sent.mend();
            }
        }
        match at {
            60 => {
                let bits = aim.bits / 3;
                coder.aim(Aim { bits, ..aim }).unwrap();
            }
            80 => coder.aim(aim).unwrap(),
            90 => sent.loose(true),
            _ => {}
        }
        let how = sent.next();
        let mut coded = Vec::new();
        let made = coder.code(&nv12(aim.size, at), how, &mut coded).unwrap();
        if coded.is_empty() {
            continue;
        }
        sent.made(how, made).write(codec, &mut coded);
        all.push(made);
        let mut asks = false;
        // Three lost at once, one alone, and all loose ones at the end.
        let lost = (40..43).contains(&at) || at == 70 || at > 100 && made.loose;
        if !lost {
            let mut rest = coded.as_slice();
            let mark = Mark::read(codec, &mut rest).unwrap();
            let coded = rest.to_vec();
            match had.judge(mark) {
                (Verdict::Good, name) => {
                    had.read(name, mark);
                    shown.push(Sample { at, made, coded });
                }
                (verdict, _) => {
                    assert_eq!(verdict, Verdict::Broken, "{at}");
                    asks = at >= asked;
                }
            }
        }
        if asks {
            asked = at + TRIP + 1;
        }
        words.push_back((at + TRIP, had.last(), asks));
    }
    (shown, all)
}

/// A call goes on over what is lost without a second beginning, and whoever
/// reads what arrived sees what went in.
///
/// A machine without an encoder proves nothing. `BAYLEE_VIDEO_HARDWARE` says
/// which it has to have, as for files.
#[test]
fn a_call_goes_on_over_what_is_lost() {
    if crate::alone("live::tests::a_call_goes_on_over_what_is_lost") {
        return;
    }
    let needed = std::env::var("BAYLEE_VIDEO_HARDWARE").unwrap_or_default();
    for (codec, name) in [
        (Codec::Av1, "av1"),
        (Codec::H265, "h265"),
        (Codec::H264, "h264"),
    ] {
        let size = Size::new(640, 384).unwrap();
        let aim = Aim {
            size,
            rate: 30,
            bits: 900_000,
        };
        let mut coder = match open(codec, aim) {
            Ok(coder) => coder,
            Err(refused) => {
                assert!(!needed.split(',').any(|n| n == name), "{name}: {refused}");
                continue;
            }
        };
        let small = Size::new(448, 256).unwrap();
        // Another size begins anew. Who cannot go back gets whole ones.
        for (size, mends) in [(size, true), (small, true), (small, false)] {
            let name = format!("{name} {size:?} {mends}");
            let aim = Aim { size, ..aim };
            coder.aim(aim).unwrap();
            let (shown, all) = call(&mut *coder, codec, aim, mends);
            assert!(all.len() > 110, "{name}: {} made", all.len());
            assert!(all[0].key && shown[0].made.key, "{name}");
            let keys = all.iter().filter(|made| made.key).count();
            assert_eq!(keys, if mends { 1 } else { 3 }, "{name}");
            assert!(all.iter().any(|made| made.loose), "{name}");
            // Two gaps of a trip and what was lost itself, and the loose ones.
            assert!(shown.len() > 84, "{name}: {} shown", shown.len());
            seen(codec, size, &shown, mends);
        }
        assert!(
            coder
                .code(&[0; 99], How::default(), &mut Vec::new())
                .is_err()
        );
    }
}

/// Everybody who can read this sees it: `mended` is for those who can go back.
fn seen(codec: Codec, size: Size, shown: &[Sample], mended: bool) {
    let setup = Setup::find(codec, &shown[0].coded).unwrap();
    let kept: Vec<_> = shown
        .iter()
        .map(|one| (one.at, setup.picture(&one.coded).unwrap().0))
        .collect();
    let whole = setup.shape().unwrap().size;
    let movie = Movie {
        video: Video {
            setup,
            pictures: kept
                .iter()
                .map(|(at, coded)| Picture { ms: at * 40, coded })
                .collect(),
            cut: (whole.0 - size.wide, whole.1 - size.high),
        },
        sound: None,
        ms: 120 * 40,
    };
    let bright = size.area() as usize;
    let to = (size.wide, size.high);
    let mut out = vec![0; crate::view::bytes(to)];
    let able = |maker: &&Maker| !mended || maker.mends(codec);
    for maker in Maker::ALL.iter().filter(able) {
        let Ok(mut reader) = Reader::open_by(&movie, std::slice::from_ref(maker)) else {
            continue;
        };
        for (at, _) in &kept {
            let name = format!("{codec:?} {size:?} {maker:?} {at}");
            assert_eq!(reader.next(to, &mut out), Ok(Some(at * 40)), "{name}");
            let source = nv12(size, *at);
            let off = apart(&out[..bright], &source[..bright]);
            // A whole one with few bits is rough, and one made from what the
            // other side does not have is worse.
            assert!(off < 1.3, "{name}: {off}");
        }
        assert_eq!(reader.next(to, &mut out), Ok(None));
    }
}

/// A message that is done does not take a call with it, and the other way
/// round: NVIDIA's driver would.
#[test]
fn whoever_came_first_may_leave_first() {
    if crate::alone("live::tests::whoever_came_first_may_leave_first") {
        return;
    }
    let size = Size::new(640, 384).unwrap();
    let (rate, bits) = (30, 900_000);
    let config = encode::Config {
        size,
        rate,
        aim: encode::Aim::Bits(bits),
    };
    let planes = Planes::new(size);
    let message = |encoder: &mut dyn encode::Encoder, at: u32| {
        encoder
            .push(&planes, at * 33, at == 0, &mut Vec::new())
            .unwrap();
    };
    let call = |coder: &mut dyn Coder, at: u32| {
        let from = if at == 0 { From::Nothing } else { From::Last };
        let how = How {
            from,
            ..How::default()
        };
        coder.code(&nv12(size, at), how, &mut Vec::new()).unwrap();
    };
    // At a camera's pace: the driver's thread looks around now and then.
    let wait = || std::thread::sleep(std::time::Duration::from_millis(33));

    let aim = Aim { size, rate, bits };
    let (Ok(mut file), Ok(mut coder)) = (encode::open(Codec::H265, config), open(Codec::H265, aim))
    else {
        return;
    };
    for at in 0..10 {
        message(&mut *file, at);
        call(&mut *coder, at);
    }
    drop(file);
    for at in 10..40 {
        call(&mut *coder, at);
        wait();
    }
    // Now the call is the older one.
    let mut file = encode::open(Codec::H265, config).unwrap();
    message(&mut *file, 0);
    drop(coder);
    for at in 1..30 {
        message(&mut *file, at);
        wait();
    }
}
