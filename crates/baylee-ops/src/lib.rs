//! The server's operating commands: `baylee-deploy`, `baylee-reboot`,
//! `baylee-orders` (what an administrator orders from the game client) and
//! `baylee-invite` (which only says the closed beta's keys are gone), each
//! a thin binary over a module here, and `baylee-server-package`, which
//! builds, signs and checks the server package a release ships ([`package`]). They were shell
//! scripts; they keep the scripts' behaviour command for command, because
//! that behaviour (what waits for which game, what runs under sudo, what
//! never reaches a command line) is what their tests pin.
pub use baylee_package as package;

pub mod deploy;
pub mod gateway;
pub mod invite;
#[cfg(unix)]
pub mod orders;
pub mod page_site;
pub mod pipeline;
mod quick;
pub use quick::read_key as staging_key;
pub mod reboot;
pub mod settings;
pub mod sh;
pub mod webclient;
