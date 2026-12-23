//! Domain types and rules for running a streetlifting competition.

mod event;
mod mass;
mod meet;
mod order;
mod ranking;
mod rules;

pub use event::{Attempt, AttemptId, AttemptTable, Event, EventId, EventKind, Judgment};
pub use mass::{Mass, MassError};
pub use meet::{Entry, EntryId, Flight, Sex, WeightClass};
pub use order::{current_attempt, lifting_order};
pub use ranking::class_places;
pub use rules::{Format, Lift, OrderTieBreak, Rules};
