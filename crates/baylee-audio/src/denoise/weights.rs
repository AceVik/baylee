//! The trained numbers of the network, read once from the packed file.
//!
//! The file holds half-precision numbers and, for the big matrices, bytes, in
//! the order and the layout [`Weights`](super::net::Weights) takes them, so
//! reading it is one pass. `examples/pack_dfn3.rs` writes it from the published
//! ONNX files.

use super::kernel::{WIDE, Wide};

static PACKED: &[u8] = include_bytes!("../../models/dfn3.bin");

/// Half-precision bits as a full number: shift into place, then let a
/// multiplication move the exponent, which treats small numbers right too.
fn widen(half: [u8; 2]) -> f32 {
    let half = u32::from(u16::from_le_bytes(half));
    let scale = f32::from_bits((127 + 112) << 23);
    let magnitude = f32::from_bits((half & 0x7fff) << 13) * scale;
    f32::from_bits(magnitude.to_bits() | (half & 0x8000) << 16)
}

/// Hands the numbers out in the file's order.
pub struct Reader(&'static [u8]);

impl Reader {
    pub fn new() -> Self {
        Self(PACKED)
    }

    /// The next number. The file and its reading order are one release's own
    /// (a test reads it to its end), so it never runs dry.
    pub fn one(&mut self) -> f32 {
        match self.0.split_first_chunk() {
            Some((half, rest)) => {
                self.0 = rest;
                widen(*half)
            }
            None => 0.0,
        }
    }

    /// The next bytes, with their signs.
    pub fn small(&mut self, out: &mut [i8]) {
        let (bytes, rest) = self.0.split_at(out.len().min(self.0.len()));
        self.0 = rest;
        for (out, byte) in out.iter_mut().zip(bytes) {
            *out = *byte as i8;
        }
    }

    pub fn row<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.one())
    }

    pub fn wide(&mut self) -> Wide {
        Wide(self.row())
    }

    pub fn taps<const N: usize>(&mut self) -> [Wide; N] {
        std::array::from_fn(|_| self.wide())
    }

    pub fn matrix(&mut self) -> Box<[Wide; WIDE]> {
        Box::new(self.taps())
    }

    pub fn groups<const IN: usize, const OUT: usize>(
        &mut self,
        count: usize,
    ) -> Box<[[[f32; OUT]; IN]]> {
        (0..count)
            .map(|_| std::array::from_fn(|_| self.row()))
            .collect()
    }

    pub fn left(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::widen;

    #[test]
    fn halves_become_their_numbers() {
        for (half, number) in [
            (0x0000u16, 0.0),
            (0x3c00, 1.0),
            (0xc000, -2.0),
            (0x3555, 0.333_251_95),
            (0x7bff, 65504.0),
            (0x0001, 5.960_464_5e-8),
            (0x8400, -6.103_515_6e-5),
        ] {
            assert_eq!(widen(half.to_le_bytes()), number, "{half:#x}");
        }
    }
}
