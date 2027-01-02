//! AV1 on the processor, for machines whose hardware and system do not know
//! it. On ARM the decoder that plays our moving backgrounds does it, with its
//! assembler. Elsewhere that has none in our builds, and the same one without
//! `unsafe` is quicker.

#[cfg(target_arch = "aarch64")]
mod fast;
#[cfg(not(target_arch = "aarch64"))]
mod safe;

#[cfg(target_arch = "aarch64")]
pub(super) use fast::Session;
#[cfg(not(target_arch = "aarch64"))]
pub(super) use safe::Session;

use super::{Refused, Use};

/// Pictures in the making at the same time.
const fn ahead(of: Use) -> u32 {
    match of {
        Use::File => 3,
        Use::Live => 1,
    }
}

fn threads() -> u32 {
    crate::threads().min(8) as u32
}

const fn refused(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}
