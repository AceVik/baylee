//! Common destination for the 8-bit, limited-range BT.709 hardware decoders.
//! Native code reads only initialized row bytes. The parent validated the
//! track and the backend checked the decoded size before requesting storage.

use crate::{AlignedPlanes, Bounds, Error, Frame, Matrix};

pub(crate) struct Destination<'a> {
    width: usize,
    height: usize,
    planes: [&'a mut [u8]; 3],
    y_stride: usize,
    c_stride: usize,
}

fn validated(width: u32, height: u32) -> bool {
    Bounds::SHIPPED_LOOP.contains_frame(width, height)
        && width.is_multiple_of(2)
        && height.is_multiple_of(2)
}

impl<'a> Destination<'a> {
    pub(crate) fn frame(out: &'a mut Frame, width: u32, height: u32) -> Self {
        assert!(validated(width, height));
        out.width = width;
        out.height = height;
        out.full_range = false;
        out.matrix = Matrix::Bt709;
        out.alpha = None;
        let (width, height) = (width as usize, height as usize);
        out.y.resize(width * height, 0);
        out.u.resize(width * height / 4, 0);
        out.v.resize(width * height / 4, 0);
        Self {
            width,
            height,
            planes: [&mut out.y, &mut out.u, &mut out.v],
            y_stride: width,
            c_stride: width / 2,
        }
    }

    pub(crate) fn aligned(out: &'a mut AlignedPlanes, width: u32, height: u32) -> Self {
        assert!(validated(width, height));
        out.prepare(width, height);
        out.full_range = false;
        out.matrix = Matrix::Bt709;
        let y_stride = out.y_stride as usize;
        let c_stride = out.c_stride as usize;
        let (y, u, v) = out.planes_mut();
        Self {
            width: width as usize,
            height: height as usize,
            planes: [y, u, v],
            y_stride,
            c_stride,
        }
    }

    /// The visible bytes only. Android chroma may be planar or strided.
    pub(crate) fn row_mut(&mut self, plane: usize, row: usize) -> Result<&mut [u8], Error> {
        let (width, stride) = match plane {
            0 if row < self.height => (self.width, self.y_stride),
            1 | 2 if row < self.height / 2 => (self.width / 2, self.c_stride),
            _ => return Err(Error::Decode("row outside the destination plane")),
        };
        let start = stride * row;
        Ok(&mut self.planes[plane][start..start + width])
    }

    #[cfg(any(not(target_os = "android"), test))]
    pub(crate) fn row_y(&mut self, row: usize, pixels: &[u8]) -> Result<(), Error> {
        if pixels.len() != self.width {
            return Err(Error::Decode("wrong luma row length"));
        }
        self.row_mut(0, row)?.copy_from_slice(pixels);
        Ok(())
    }

    #[cfg(any(not(target_os = "android"), test))]
    pub(crate) fn row_uv(&mut self, row: usize, chroma: &[u8]) -> Result<(), Error> {
        if row >= self.height / 2 || chroma.len() != self.width {
            return Err(Error::Decode("invalid chroma row"));
        }
        let start = row * self.c_stride;
        let end = start + self.width / 2;
        let [_, u, v] = &mut self.planes;
        for (&[cb, cr], (u, v)) in chroma
            .as_chunks::<2>()
            .0
            .iter()
            .zip(u[start..end].iter_mut().zip(&mut v[start..end]))
        {
            *u = cb;
            *v = cr;
        }
        Ok(())
    }

    /// For contiguous, initialized surfaces, including cropped coded frames.
    #[cfg(any(target_os = "windows", test))]
    pub(crate) fn copy(
        mut self,
        y: &[u8],
        y_stride: usize,
        uv: &[u8],
        uv_stride: usize,
    ) -> Result<(), Error> {
        let fits = |length: usize, stride: usize, height: usize| {
            stride >= self.width
                && (height - 1)
                    .checked_mul(stride)
                    .and_then(|offset| offset.checked_add(self.width))
                    .is_some_and(|end| end <= length)
        };
        if !fits(y.len(), y_stride, self.height) || !fits(uv.len(), uv_stride, self.height / 2) {
            return Err(Error::Decode("invalid NV12 plane length or stride"));
        }
        for row in 0..self.height {
            let start = row * y_stride;
            self.row_y(row, &y[start..start + self.width])?;
        }
        for row in 0..self.height / 2 {
            let start = row * uv_stride;
            self.row_uv(row, &uv[start..start + self.width])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coded_padding_is_ignored_and_chroma_round_trips_into_both_layouts() {
        for width in [2, 6, 74, 750, 1280, 1800, 3840] {
            let w = width as usize;
            let y_step = w + 9;
            let c_step = w + 31;
            let samples = |count: usize| (0..251u8).cycle().take(count).collect::<Vec<_>>();
            let y = samples(8 * y_step);
            let uv = samples(4 * c_step);
            let mut packed = Frame {
                alpha: Some(vec![255]),
                ..Frame::default()
            };
            let mut aligned = AlignedPlanes::default();
            Destination::frame(&mut packed, width, 6)
                .copy(&y, y_step, &uv, c_step)
                .unwrap();
            Destination::aligned(&mut aligned, width, 6)
                .copy(&y, y_step, &uv, c_step)
                .unwrap();
            assert!(packed.alpha.is_none());
            assert!(!packed.full_range && !aligned.full_range);
            assert_eq!(packed.matrix, Matrix::Bt709);
            assert_eq!(aligned.matrix, Matrix::Bt709);
            for row in 0..6 {
                let ys = row * aligned.y_stride as usize;
                assert_eq!(
                    &packed.y[row * w..row * w + w],
                    &y[row * y_step..row * y_step + w]
                );
                assert_eq!(
                    &aligned.y_plane()[ys..ys + w],
                    &y[row * y_step..row * y_step + w]
                );
            }
            for row in 0..3 {
                for col in 0..w / 2 {
                    let i = row * w / 2 + col;
                    let j = row * aligned.c_stride as usize + col;
                    let src = row * c_step + 2 * col;
                    assert_eq!([packed.u[i], packed.v[i]], uv[src..src + 2]);
                    assert_eq!(
                        [aligned.u_plane()[j], aligned.v_plane()[j]],
                        uv[src..src + 2]
                    );
                }
            }
        }
    }

    #[test]
    fn malformed_rows_and_overflowing_strides_are_refused() {
        let mut packed = Frame::default();
        let mut out = Destination::frame(&mut packed, 4, 4);
        assert!(out.row_mut(3, 0).is_err());
        assert!(out.row_mut(1, 2).is_err());
        assert!(out.row_mut(2, 1).is_ok());
        assert!(out.row_y(4, &[0; 4]).is_err());
        assert!(out.row_y(0, &[0; 5]).is_err());
        assert!(out.row_uv(2, &[0; 4]).is_err());
        assert!(out.row_uv(0, &[0; 3]).is_err());
        assert!(out.copy(&[0; 16], 4, &[0; 8], usize::MAX).is_err());
        for (len, pitch) in [(15, 4), (16, 3), (16, usize::MAX)] {
            assert!(
                Destination::frame(&mut packed, 4, 4)
                    .copy(&[0; 16][..len], pitch, &[0; 8], 4)
                    .is_err()
            );
        }
    }
}
