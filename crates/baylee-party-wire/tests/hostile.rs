//! Broken, cut, doubled and spliced messages against every reader that sees
//! another person's bytes. The same on every run; `fuzz/` goes further with
//! coverage from the same start.

#[allow(dead_code, reason = "each test binary uses its share")]
mod samples;

use baylee_party_wire::hostile;
use rand_chacha::ChaCha8Rng;
use rand_core::{Rng, SeedableRng};

/// Changes a message the way a careless or a hostile sender would.
fn mutate(rng: &mut ChaCha8Rng, samples: &[Vec<u8>]) -> Vec<u8> {
    let mut below = |most: usize| rng.next_u32() as usize % most.max(1);
    let mut bytes = samples[below(samples.len())].clone();
    for _ in 0..=below(4) {
        let at = below(bytes.len());
        match below(8) {
            0 => bytes.truncate(at),
            1 if !bytes.is_empty() => bytes[at] = [0, 1, 0x7f, 0x80, 0xff][below(5)],
            2 if !bytes.is_empty() => bytes[at] ^= 1 << below(8),
            3 => bytes.insert(at, u8::try_from(below(256)).unwrap()),
            4 if !bytes.is_empty() => drop(bytes.remove(at)),
            5 => {
                let part = bytes[at..].to_vec();
                bytes.extend(part);
            }
            6 => {
                let other = &samples[below(samples.len())];
                let from = below(other.len());
                bytes.truncate(at);
                bytes.extend_from_slice(&other[from..]);
            }
            _ => bytes.extend(std::iter::repeat_n(b'[', below(4096))),
        }
    }
    bytes
}

fn drive(seed: u64, samples: &[Vec<u8>], reader: fn(&[u8])) {
    for sample in samples {
        reader(sample);
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    for _ in 0..30_000 {
        reader(&mutate(&mut rng, samples));
    }
}

#[test]
fn nothing_at_the_door_breaks_its_reader() {
    drive(1, &samples::at_the_door(), hostile::at_the_door);
}

#[test]
fn no_opening_breaks_its_reader() {
    drive(2, &samples::openings(), hostile::opening);
}

#[test]
fn no_packet_breaks_its_reader() {
    drive(3, &samples::packets(), hostile::packet);
}

#[test]
fn nothing_in_the_room_breaks_its_reader() {
    drive(4, &samples::in_the_room(), hostile::in_the_room);
}
