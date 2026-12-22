//! Domain types and rules for running a streetlifting competition.

mod event;
mod mass;
mod rules;

pub use event::{Attempt, AttemptId, AttemptTable, EntryId, Event, EventId, EventKind, Judgment};
pub use mass::{Mass, MassError};
pub use rules::{Format, Lift, Rules};
