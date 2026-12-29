//! The server's operating commands: `baylee-deploy`, `baylee-reboot` and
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
pub mod page_site;
pub mod pipeline;
pub mod reboot;
pub mod settings;
pub mod sh;
pub mod webclient;
