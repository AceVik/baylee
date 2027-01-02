//! Single bits of a codec's header, most significant first.
#![forbid(unsafe_code)]

use crate::Error;

pub(crate) struct Bits<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Bits<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    /// How many bits were read.
    #[cfg(any(target_os = "windows", test, feature = "measure"))]
    pub fn at(&self) -> usize {
        self.at
    }

    /// The next `count` bits, at most 32.
    pub fn take(&mut self, count: u32) -> Result<u32, Error> {
        debug_assert!(count <= 32);
        let mut value = 0u64;
        for _ in 0..count {
            let byte = *self.bytes.get(self.at / 8).ok_or(Error::Short)?;
            value = value << 1 | u64::from(byte >> (7 - self.at % 8) & 1);
            self.at += 1;
        }
        Ok(u32::try_from(value).unwrap_or(u32::MAX))
    }

    pub fn flag(&mut self) -> Result<bool, Error> {
        Ok(self.take(1)? == 1)
    }

    pub fn skip(&mut self, count: usize) -> Result<(), Error> {
        self.at += count;
        if self.at > self.bytes.len() * 8 {
            return Err(Error::Short);
        }
        Ok(())
    }

    /// An unsigned Exp-Golomb code (H.264 and H.265 §9.1, and AV1's `uvlc`).
    pub fn golomb(&mut self) -> Result<u32, Error> {
        let mut zeros = 0;
        while !self.flag()? {
            zeros += 1;
            if zeros > 31 {
                return Err(Error::Foreign("number"));
            }
        }
        Ok((1u32 << zeros) - 1 + self.take(zeros)?)
    }
}

/// A NAL unit's payload without the bytes that keep start codes out of it.
pub(crate) fn unescaped(unit: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(unit.len());
    let mut zeros = 0;
    for &byte in unit {
        if zeros >= 2 && byte == 3 {
            zeros = 0;
            continue;
        }
        zeros = if byte == 0 { zeros + 1 } else { 0 };
        out.push(byte);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_come_out_as_they_were_written() {
        // 1, 010, 011, 00100, then three bits of five.
        let mut bits = Bits::new(&[0b1010_0110, 0b0100_1010]);
        assert_eq!(bits.golomb(), Ok(0));
        assert_eq!(bits.golomb(), Ok(1));
        assert_eq!(bits.golomb(), Ok(2));
        assert_eq!(bits.golomb(), Ok(3));
        assert_eq!(bits.take(3), Ok(5));
        assert_eq!(bits.take(2), Err(Error::Short));
        assert!(Bits::new(&[0; 9]).golomb().is_err());
        assert_eq!(unescaped(&[1, 0, 0, 3, 1, 0, 0, 3]), [1, 0, 0, 1, 0, 0]);
    }
}
