//! Private decoder output. The parent fixes all plane lengths from the
//! verified track. Only a checked colour tag and the actual samples cross
//! the pipe, never pointers, strides, offsets or allocation instructions.

use std::io::{self, Read, Write};

use baylee_avif::{Bounds, Frame, Matrix};

const BT709: u8 = 1;
const FULL_RANGE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Layout {
    width: u32,
    height: u32,
    alpha: bool,
}

/// Exactly the native 8-bit planes the worker verified and read in order.
/// The renderer gets no child-controlled offsets, lengths or matrix values.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Packed {
    layout: Layout,
    pub(crate) matrix: Matrix,
    pub(crate) full_range: bool,
}

impl Packed {
    pub(crate) fn matches(self, width: u32, height: u32, bytes: usize) -> bool {
        (self.layout.width, self.layout.height) == (width, height)
            && bytes == self.layout.payload() - 1
    }

    pub(crate) fn alpha(self) -> bool {
        self.layout.alpha
    }
}

impl Layout {
    pub(super) fn new(width: u32, height: u32, alpha: bool) -> Option<Self> {
        Bounds::COSMETIC
            .contains_frame(width, height)
            .then_some(Self {
                width,
                height,
                alpha,
            })
    }

    fn luma(self) -> usize {
        (self.width * self.height) as usize
    }

    fn chroma(self) -> usize {
        (self.width.div_ceil(2) * self.height.div_ceil(2)) as usize
    }

    // One tag byte, 4:2:0 and optional full-size alpha. Each plane is at
    // most two million bytes, including for odd or one-pixel sides.
    fn payload(self) -> usize {
        1 + self.luma() * (1 + usize::from(self.alpha)) + self.chroma() * 2
    }

    fn header(self, input: &mut impl Read) -> io::Result<Packed> {
        let mut header = [0; 5];
        input.read_exact(&mut header)?;
        let [a, b, c, d, tag] = header;
        if u32::from_be_bytes([a, b, c, d]) as usize != self.payload()
            || tag & !(BT709 | FULL_RANGE) != 0
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Packed {
            layout: self,
            matrix: if tag & BT709 != 0 {
                Matrix::Bt709
            } else {
                Matrix::Bt601
            },
            full_range: tag & FULL_RANGE != 0,
        })
    }

    pub(super) fn read_packed(
        self,
        input: &mut impl Read,
        data: &mut Vec<u8>,
    ) -> io::Result<Packed> {
        let packed = self.header(input)?;
        data.resize(self.payload() - 1, 0);
        input.read_exact(data)?;
        Ok(packed)
    }

    pub(super) fn read(self, input: &mut impl Read, pixels: &mut Frame) -> io::Result<()> {
        let packed = self.header(input)?;
        pixels.width = self.width;
        pixels.height = self.height;
        pixels.matrix = packed.matrix;
        pixels.full_range = packed.full_range;
        pixels.y.resize(self.luma(), 0);
        pixels.u.resize(self.chroma(), 0);
        pixels.v.resize(self.chroma(), 0);
        input.read_exact(&mut pixels.y)?;
        input.read_exact(&mut pixels.u)?;
        input.read_exact(&mut pixels.v)?;
        if self.alpha {
            let alpha = pixels.alpha.get_or_insert_with(Vec::new);
            alpha.resize(self.luma(), 0);
            input.read_exact(alpha)?;
        } else {
            pixels.alpha = None;
        }
        Ok(())
    }

    pub(super) fn write(self, output: &mut impl Write, pixels: &Frame) -> io::Result<()> {
        if (pixels.width, pixels.height) != (self.width, self.height)
            || pixels.y.len() != self.luma()
            || pixels.u.len() != self.chroma()
            || pixels.v.len() != self.chroma()
            || pixels.alpha.as_ref().map(Vec::len) != self.alpha.then(|| self.luma())
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let length = u32::try_from(self.payload()).map_err(|_| io::ErrorKind::InvalidData)?;
        let tag = (u8::from(pixels.matrix == Matrix::Bt709) * BT709)
            | (u8::from(pixels.full_range) * FULL_RANGE);
        output.write_all(&length.to_be_bytes())?;
        output.write_all(&[tag])?;
        output.write_all(&pixels.y)?;
        output.write_all(&pixels.u)?;
        output.write_all(&pixels.v)?;
        if let Some(alpha) = &pixels.alpha {
            output.write_all(alpha)?;
        }
        output.flush()
    }
}
