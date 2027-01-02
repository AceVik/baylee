//! A transfer can be cancelled even while its worker is returning a receipt.
use super::{Media, Sealed, api};

/// Reasons the chat can explain without displaying server text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Failure {
    /// Input or opened file could not be read.
    Broken,
    /// The service could not complete the request.
    Busy,
    /// The file is unavailable for this session.
    Gone,
    /// Central refused the operation.
    Refused,
    /// The upload may have landed.
    Uncertain,
    /// A report was filed but the voluntary copy did not arrive.
    Evidence,
}

/// Publication state, independent of the window and network implementation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transfer {
    /// The player chose a file.
    #[default]
    Picked,
    /// Ready to review.
    Prepared,
    /// Encoding and sealing, with the hundredths done.
    Sealing(u8),
    /// Bytes passed to the transport and total.
    Sending(u32, u32),
    /// A receipt released the message.
    Sent,
    /// A retry must reconcile an uncertain upload first.
    Failed(Failure),
    /// Discard late completions.
    Cancelled,
}

impl Transfer {
    /// How much of the work or of the upload is done, of a hundred.
    #[must_use]
    pub fn hundredths(self) -> Option<u8> {
        let (sent, total) = match self {
            // A still is made before anybody could read a number.
            Self::Sealing(0) => return None,
            Self::Sealing(share) => return Some(share.min(100)),
            Self::Sending(sent, total) => (sent, total),
            _ => return None,
        };
        let share = u64::from(sent) * 100 / u64::from(total.max(1));
        u8::try_from(share.min(100)).ok()
    }

    /// The same step with its worker's count.
    #[must_use]
    pub fn at(self, (done, total): (u32, u32)) -> Self {
        match self {
            Self::Sending(..) if total > 0 => Self::Sending(done, total),
            Self::Sealing(_) => Self::Sealing(u8::try_from(done).unwrap_or(100)),
            other => other,
        }
    }

    /// Only release a message once, and only for an active upload.
    pub fn publish(&mut self, sealed: &Sealed, receipt: api::Stored) -> Option<Media> {
        if !matches!(self, Self::Sending(..)) {
            return None;
        }
        let file = sealed.stored(receipt)?;
        *self = Self::Sent;
        Some(file)
    }
}
