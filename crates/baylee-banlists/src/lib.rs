//! Reads a format's official ban list from its own web page.
//!
//! Everything here is a pure function of a page's text: the gateway, which
//! puts a changed list into force, and `cargo tools`, which only compares,
//! share one reader and one set of guards. A page is untrusted input
//! ([`council`]); nothing in it is followed, evaluated or shown.

pub mod ask;
pub mod council;
pub mod fetch;
pub mod names;
pub mod official;
pub mod page;
