//! A whole party over real sockets: as it should go, and as somebody on the
//! network can try to spoil it.

mod common;
mod evening;
#[cfg(target_os = "linux")]
mod network;
mod siege;
