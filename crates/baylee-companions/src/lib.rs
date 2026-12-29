//! What a gateway brings along (owner, 27.12.2026): started with nothing but
//! a database address, `baylee-gateway` runs a whole Baylee.
//!
//! The program an operator starts first decides ([`parts::plan`]) whether a
//! part is neither the operator's own nor switched off. If none is, it serves
//! in its own process, as it always did. Otherwise it is the *supervisor*: it
//! listens on nothing and holds no database, and it starts the serving gateway
//! and then the parts as its children. The process that faces the internet so
//! still starts no program.
//!
//! - [`parts`]: the parts, as data;
//! - [`wire`]: what supervisor and gateway tell each other;
//! - [`order`]: what an administrator orders of the supervisor;
//! - [`launch`]: what the operator started, which picks the release that runs
//!   and judges a new one;
//! - [`locks`]: who is at work on a state directory;
//! - [`supervisor`]: the parent of the parts, in order, health and updates;
//! - [`fetch`], [`state`] and [`store`]: the release's signed package, from
//!   GitHub into a directory of this user's own;
//!
//! *What the operator set up is theirs; what they did not, the gateway starts.*
#![deny(unsafe_code)]

mod assemble;
mod child;
pub mod fetch;
pub mod launch;
pub mod lines;
pub mod locks;
pub mod order;
pub mod parts;
mod record;
pub mod state;
pub mod store;
pub mod supervisor;
#[cfg(any(test, feature = "test-source"))]
pub mod testkit;
mod update;
pub mod wire;
