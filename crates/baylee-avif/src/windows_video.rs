//! Windows uses the vendor's D3D11 video decoder through Media Foundation.
//! Do not make MF a link-time dependency: systems without the optional media
//! components (e.g. Windows N) must still start the game and use rav1d.
//! Only the MP4 writer and the surface layout need no Windows runtime.
#[cfg(target_os = "windows")]
mod api;
mod mp4;
mod nv12;
#[cfg(target_os = "windows")]
mod reader;
#[cfg(target_os = "windows")]
mod source;
#[cfg(all(test, target_os = "windows"))]
mod tests;

#[cfg(target_os = "windows")]
pub(crate) use reader::Decoder;
