//! The shared table driver, separated by transport responsibility.
mod actions;
mod connections;
mod control;
mod endings;
pub(super) mod guarded;
mod runtime;
mod timing;
