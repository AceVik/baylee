//! Copy only the visible rectangle. Decoder textures can be padded to a
//! macroblock boundary. The `IMF2DBuffer` contiguous copy removes row pitch,
//! but its dimensions can still be either visible or coded.

use crate::{AlignedPlanes, Error, Frame, nv12::Destination};

#[derive(Default)]
pub(super) struct Picture {
    pub(super) bytes: Vec<u8>,
    width: usize,
    height: usize,
    stride: usize,
    luma_end: usize,
}

impl Picture {
    /// The exact length must agree with one of the checked geometries.
    /// No driver-supplied stride or padding participates in allocation.
    pub(super) fn prepare(
        &mut self,
        visible: (u32, u32),
        coded: (u32, u32),
        texture: (u32, u32),
        bytes: u32,
    ) -> Result<(), Error> {
        let (w, h) = visible;
        let known = |n: u32, actual: u32| {
            (1..=3840).contains(&n)
                && n.is_multiple_of(2)
                && actual.is_multiple_of(2)
                && (n..=n.next_multiple_of(256)).contains(&actual)
        };
        if !known(w, coded.0) || !known(h, coded.1) || !known(w, texture.0) || !known(h, texture.1)
        {
            return Err(Error::Decode("unexpected NV12 geometry"));
        }
        let (stride, lines) = [visible, coded, texture]
            .into_iter()
            .find(|&(width, height)| width * height * 3 / 2 == bytes)
            .ok_or(Error::Decode("unexpected NV12 size"))?;
        self.width = w as usize;
        self.height = h as usize;
        self.stride = stride as usize;
        self.luma_end = self.stride * lines as usize;
        self.bytes.resize(bytes as usize, 0);
        Ok(())
    }

    fn copy(&self, out: Destination<'_>) -> Result<(), Error> {
        let (luma, chroma) = self.bytes.split_at(self.luma_end);
        out.copy(luma, self.stride, chroma, self.stride)
    }

    pub(super) fn unpack(&self, out: &mut Frame) -> Result<(), Error> {
        self.copy(Destination::frame(
            out,
            self.width as u32,
            self.height as u32,
        ))
    }

    pub(super) fn unpack_aligned(&self, out: &mut AlignedPlanes) -> Result<(), Error> {
        self.copy(Destination::aligned(
            out,
            self.width as u32,
            self.height as u32,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Matrix;

    #[test]
    fn padded_surfaces_split_to_the_same_visible_pixels_in_both_paths() {
        let mut picture = Picture::default();
        for (width, height) in [(2u32, 2u32), (750, 1050), (1800, 720)] {
            let visible = (width, height);
            let texture = (width.next_multiple_of(128), height.next_multiple_of(128));
            let coded = (width.next_multiple_of(16), height.next_multiple_of(16));
            for (stride, lines) in [visible, coded, texture] {
                let length = stride * lines * 3 / 2;
                picture.prepare(visible, coded, texture, length).unwrap();
                for (i, b) in picture.bytes.iter_mut().enumerate() {
                    *b = (i % 251) as u8;
                }
                let mut packed = Frame {
                    alpha: Some(vec![1]),
                    full_range: true,
                    ..Frame::default()
                };
                picture.unpack(&mut packed).unwrap();
                let mut aligned = AlignedPlanes::default();
                picture.unpack_aligned(&mut aligned).unwrap();
                assert!(packed.alpha.is_none());
                assert_eq!(packed.matrix, Matrix::Bt709);
                assert!(!packed.full_range);
                let y_stride = aligned.y_stride;
                let c_stride = aligned.c_stride;
                for row in 0..height {
                    for col in 0..width {
                        let source = picture.bytes[(row * stride + col) as usize];
                        assert_eq!(packed.y[(row * width + col) as usize], source);
                        assert_eq!(aligned.data[(row * y_stride + col) as usize], source);
                    }
                }
                for row in 0..height / 2 {
                    for col in 0..width / 2 {
                        let offset = ((lines + row) * stride + col * 2) as usize;
                        let linear = (row * (width / 2) + col) as usize;
                        let plane = (height * y_stride + row * c_stride + col) as usize;
                        assert_eq!(packed.u[linear], picture.bytes[offset]);
                        assert_eq!(packed.v[linear], picture.bytes[offset + 1]);
                        assert_eq!(aligned.data[plane], packed.u[linear]);
                        assert_eq!(
                            aligned.data[plane + (height * c_stride / 2) as usize],
                            packed.v[linear]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn foreign_geometry_and_untrusted_sizes_do_not_allocate() {
        let mut p = Picture::default();
        for size in [(2, 0), (0, 2), (2, 1), (1024, 2), (u32::MAX, 2)] {
            assert!(p.prepare((2, 2), size, (2, 2), 6).is_err());
            assert!(p.prepare((2, 2), (2, 2), size, 6).is_err());
            assert!(p.prepare(size, (2, 2), (2, 2), 6).is_err());
        }
        for bytes in [0, 5, 7, u32::MAX] {
            assert!(p.prepare((2, 2), (2, 2), (2, 2), bytes).is_err());
        }
        assert_eq!(p.bytes.capacity(), 0);
    }
}
