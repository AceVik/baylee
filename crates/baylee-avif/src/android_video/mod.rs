//! Hardware video for Android's bundled scene loops. The SDK exposes
//! the hardware flag starting at API 29. Older devices use software.
//! Portable tests exercise packet boundaries and native plane copies.

mod buffers;
#[cfg(target_os = "android")]
mod codec;
#[cfg(target_os = "android")]
mod decoder;
mod packets;

#[cfg(target_os = "android")]
pub(crate) use decoder::Decoder;

#[derive(Debug)]
struct Failed;

type Attempt<T> = Result<T, Failed>;
