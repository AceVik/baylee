#![expect(clippy::cast_precision_loss, reason = "small numbers of samples")]

use std::f32::consts::TAU;

use super::*;

const PLAN: Plan = Plan {
    bits: 32_000,
    loss: 0.,
    near: false,
    copies: false,
    sketch: 0,
};

/// A made-up voice: overtones that grow louder and softer.
pub(crate) fn sing(count: u64) -> [f32; FRAME] {
    std::array::from_fn(|i| {
        let t = (count as usize * FRAME + i) as f32 / RATE as f32;
        let loud = 0.5 + 0.5 * (TAU * 3. * t).sin();
        let tone = |k: i32| (TAU * 140. * k as f32 * t).sin() / k as f32;
        0.2 * loud * (1..8).map(tone).sum::<f32>()
    })
}

fn loudness(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

fn roll(state: &mut u32) -> usize {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) as usize
}

#[test]
fn a_voice_comes_out_as_loud_as_it_went_in() {
    let mut speaker = Speaker::new(PLAN).unwrap();
    let mut ear = Ear::new();
    let (mut said, mut heard) = (Vec::new(), Vec::new());
    for count in 0..150 {
        let frame = sing(count);
        said.extend(frame);
        let bytes = speaker.say(&frame).unwrap();
        ear.take(Packet {
            number: count as u16,
            at: (count as usize * FRAME) as u32,
            bytes,
        });
        for _ in 0..2 {
            let mut out = [0.; STEP];
            ear.give(&mut out);
            heard.extend(out);
        }
    }
    let (said, heard) = (loudness(&said[48_000..]), loudness(&heard[48_000..]));
    assert!((heard / said - 1.).abs() < 0.1, "{said} {heard}");
}

#[test]
fn numbers_may_begin_anywhere_and_start_anew() {
    let mut speaker = Speaker::new(PLAN).unwrap();
    let mut ear = Ear::new();
    let mut out = [0.; STEP];
    for count in 0..200_u32 {
        let bytes = speaker.say(&sing(count.into())).unwrap();
        ear.take(Packet {
            number: 65_450_u16.wrapping_add(count as u16),
            at: (u32::MAX - 90_000).wrapping_add(count * FRAME as u32),
            bytes,
        });
        ear.give(&mut out);
        ear.give(&mut out);
    }
    let account = ear.account();
    assert!(account.invented < account.given / 20, "{account:?}");
}

#[test]
fn one_gap_is_no_word_to_the_other_side_but_more_are() {
    let mut speaker = Speaker::new(PLAN).unwrap();
    let mut ear = Ear::new();
    let mut out = [0.; STEP];
    // What the ear says at the end of each second, of which these have a hole
    // of a tenth in them.
    let mut second = {
        let mut count = 0_u32;
        move |hole: bool| {
            for at in 0..50 {
                let bytes = speaker.say(&sing(count.into())).unwrap();
                if !(hole && (20..25).contains(&at)) {
                    ear.take(Packet {
                        number: count as u16,
                        at: count * FRAME as u32,
                        bytes,
                    });
                }
                ear.give(&mut out);
                ear.give(&mut out);
                count += 1;
            }
            ear.breaks()
        }
    };
    // The beginning may be one.
    for _ in 0..40 {
        second(false);
    }
    assert!(!second(true));
    assert!((0..3).all(|_| !second(false)));
    assert!(second(true));
    assert!(!(0..30).map(|_| second(false)).last().unwrap());
    // And not when the next one comes a minute later.
    assert!(!second(true));
}

/// The other side can send anything. Nothing of it may stop the client.
/// `BAYLEE_EAR_TRIES` has it try for longer.
#[test]
fn whatever_arrives_the_ear_goes_on() {
    let mut speaker = Speaker::new(Plan {
        loss: 0.3,
        near: true,
        sketch: 30,
        ..PLAN
    })
    .unwrap();
    let real: Vec<Vec<u8>> = (0..60)
        .map(|count| speaker.say(&sing(count)).unwrap().to_vec())
        .collect();
    let tries = std::env::var("BAYLEE_EAR_TRIES");
    let tries = tries.map_or(24, |tries| tries.parse().unwrap());
    for seed in 0..tries {
        let mut state = u32::wrapping_mul(seed, 77_777) + 5;
        let mut ear = Ear::new();
        let (mut number, mut at) = (roll(&mut state) as u16, roll(&mut state) as u32);
        for _ in 0..400 {
            let mut bytes = real[roll(&mut state) % real.len()].clone();
            match roll(&mut state) % 8 {
                0 => {
                    bytes = (0..roll(&mut state) % 1_400)
                        .map(|_| roll(&mut state) as u8)
                        .collect();
                }
                1 => bytes.truncate(roll(&mut state) % 12),
                2..=4 => {
                    for _ in 0..=roll(&mut state) % 6 {
                        let place = roll(&mut state) % bytes.len().max(1);
                        if let Some(byte) = bytes.get_mut(place) {
                            *byte = roll(&mut state) as u8;
                        }
                    }
                }
                _ => {}
            }
            match roll(&mut state) % 30 {
                0 => number = roll(&mut state) as u16,
                1 => at = (roll(&mut state) * 977) as u32,
                2 => at = at.wrapping_sub(FRAME as u32 * 3),
                3 => number = number.wrapping_add(40),
                _ => {}
            }
            number = number.wrapping_add(1);
            at = at.wrapping_add((roll(&mut state) % 4 * 480) as u32);
            ear.take(Packet {
                number,
                at,
                bytes: &bytes,
            });
            for _ in 0..roll(&mut state) % 4 {
                let mut out = [0.; STEP];
                ear.give(&mut out);
                assert!(out.iter().all(|x| x.is_finite() && x.abs() <= 1.));
            }
        }
    }
}
