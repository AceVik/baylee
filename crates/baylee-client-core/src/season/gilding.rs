//! What a shader needs to know of a line of letters to gild it: the letters,
//! how near a point is to one of them, and how much of them is around it.

/// How often a box is drawn over the line for a soft edge: three times is a
/// bell to the eye.
const PASSES: usize = 3;

/// The letters' coverage, `wide` values a row, with two soft copies of it:
/// red is the letters, green what lies within about `near` of them, blue what
/// lies within about `far`. Empty for a line without letters.
#[must_use]
pub fn mask(cover: &[u8], wide: usize, near: usize, far: usize) -> Vec<u8> {
    if wide == 0 || cover.len() < wide || cover.iter().all(|c| *c == 0) {
        return Vec::new();
    }
    let (near, far) = (soft(cover, wide, near), soft(cover, wide, far));
    cover
        .iter()
        .zip(near)
        .zip(far)
        .flat_map(|((cover, near), far)| [*cover, near, far, u8::MAX])
        .collect()
}

fn soft(cover: &[u8], wide: usize, reach: usize) -> Vec<u8> {
    let high = cover.len() / wide;
    // Each pass adds a third of the spread.
    let half = (reach / PASSES).max(1);
    let mut now: Vec<f32> = cover.iter().map(|c| f32::from(*c)).collect();
    let mut line = Vec::new();
    for _ in 0..PASSES {
        for row in 0..high {
            along(&mut now, &mut line, half, wide, |i| row * wide + i);
        }
        for column in 0..wide {
            along(&mut now, &mut line, half, high, |i| i * wide + column);
        }
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
    now.iter()
        .map(|c| c.round().clamp(0.0, 255.0) as u8)
        .collect()
}

/// The mean of each value and `half` neighbours on both sides of it; beyond
/// the ends there is nothing.
fn along(
    now: &mut [f32],
    line: &mut Vec<f32>,
    half: usize,
    count: usize,
    at: impl Fn(usize) -> usize,
) {
    line.clear();
    line.extend((0..count).map(|i| now[at(i)]));
    #[allow(clippy::cast_precision_loss)] // a few dozen
    let share = 1.0 / (2 * half + 1) as f32;
    let mut sum: f32 = line.iter().take(half).sum();
    for i in 0..count {
        sum += line.get(i + half).copied().unwrap_or(0.0);
        if i > half {
            sum -= line[i - half - 1];
        }
        now[at(i)] = sum * share;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_soft_around_itself() {
        // A bar in the middle of 60 by 30.
        let (wide, high) = (60, 30);
        let cover: Vec<u8> = (0..wide * high)
            .map(|i| (i % wide, i / wide))
            .map(|(x, y)| u8::from((25..35).contains(&x) && (10..20).contains(&y)) * 255)
            .collect();
        let mask = mask(&cover, wide, 3, 9);
        let at = |x: usize, y: usize| -> [u8; 4] {
            let i = (y * wide + x) * 4;
            mask[i..i + 4].try_into().unwrap()
        };
        assert_eq!(mask.len(), wide * high * 4);
        let [cover, near, far, _] = at(30, 15);
        assert!(cover == 255 && near > 240 && far > 100, "{near} {far}");
        // Beside it: near falls off first.
        assert_eq!(at(37, 15)[0], 0);
        assert!(at(36, 15)[1] > 20 && at(41, 15)[1] == 0);
        assert!(at(41, 15)[2] > 5 && at(55, 15)[2] == 0);
        // The same to both sides, along and across.
        assert!(at(22, 15)[2].abs_diff(at(37, 15)[2]) <= 1);
        assert!(at(30, 7)[2].abs_diff(at(30, 22)[2]) <= 1);
        assert!(at(30, 7)[2].abs_diff(at(22, 15)[2]) <= 1);
    }

    #[test]
    fn nothing_written_is_no_mask() {
        assert!(mask(&[], 0, 2, 4).is_empty());
        assert!(mask(&[0; 12], 4, 2, 4).is_empty());
    }
}
