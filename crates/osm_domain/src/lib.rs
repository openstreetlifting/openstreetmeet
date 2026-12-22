//! Domain types and rules for running a streetlifting competition.
//!
//! This crate performs no I/O and never reads the clock.

mod mass;

pub use mass::{Mass, MassError};
