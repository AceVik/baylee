//! Fixed binary layouts, read without a panic and without an allocation that
//! the sender chose the size of.

use crate::Broken;

/// Reads a message front to back.
pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, count: usize) -> Result<&'a [u8], Broken> {
        let (head, rest) = self.0.split_at_checked(count).ok_or(Broken)?;
        self.0 = rest;
        Ok(head)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], Broken> {
        self.take(N)?.try_into().map_err(|_| Broken)
    }

    pub fn byte(&mut self) -> Result<u8, Broken> {
        Ok(self.array::<1>()?[0])
    }

    pub fn short(&mut self) -> Result<u16, Broken> {
        self.array().map(u16::from_be_bytes)
    }

    pub fn word(&mut self) -> Result<u32, Broken> {
        self.array().map(u32::from_be_bytes)
    }

    pub fn long(&mut self) -> Result<u64, Broken> {
        self.array().map(u64::from_be_bytes)
    }

    pub fn id(&mut self) -> Result<uuid::Uuid, Broken> {
        self.array().map(uuid::Uuid::from_bytes)
    }

    /// A line of at most `most` bytes behind its length.
    pub fn text(&mut self, most: usize) -> Result<&'a str, Broken> {
        let length = usize::from(self.byte()?);
        if length > most {
            return Err(Broken);
        }
        std::str::from_utf8(self.take(length)?).map_err(|_| Broken)
    }

    /// The message ends here.
    pub fn end(self) -> Result<(), Broken> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Broken)
        }
    }

    /// Only padding is left.
    pub fn padding(self) -> Result<(), Broken> {
        if self.0.iter().all(|byte| *byte == 0) {
            Ok(())
        } else {
            Err(Broken)
        }
    }
}

/// Appends a line behind its length, cut to `most` bytes at a character.
pub(crate) fn put_text(out: &mut Vec<u8>, text: &str, most: usize) {
    let mut end = text.len().min(most).min(usize::from(u8::MAX));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    out.push(u8::try_from(end).unwrap_or(0));
    out.extend_from_slice(&text.as_bytes()[..end]);
}
