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

use super::Refused;

/// Pictures in the making at the same time.
const AHEAD: u32 = 3;

fn threads() -> u32 {
    std::thread::available_parallelism()
        .map_or(2, std::num::NonZero::get)
        .min(8) as u32
}

const fn refused(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}
