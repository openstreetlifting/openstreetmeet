//! Domain types and rules for running a streetlifting competition.

mod mass;
mod rules;

pub use mass::{Mass, MassError};
pub use rules::{Format, Lift, Rules};
