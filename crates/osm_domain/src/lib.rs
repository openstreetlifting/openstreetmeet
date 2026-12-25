//! Domain types and rules for running a streetlifting competition.

mod event;
mod mass;
mod meet;
mod order;
mod proposal;
mod ranking;
mod record;
mod rules;
mod validate;

pub use event::{
    Attempt, AttemptId, AttemptTable, Declaration, Event, EventId, EventKind, Judgment, Override,
    OverrideError, current_rules, meet_has_started,
};
pub use mass::{Mass, MassError};
pub use meet::{
    AgeRange, Division, Entry, EntryError, EntryId, Flight, Sex, WeightClass, WeightClasses,
    validate_entry,
};
pub use order::{current_attempt, lifting_order};
pub use proposal::proposed_load;
pub use ranking::class_places;
pub use rules::{Format, Lift, LiftRules, OrderTieBreak, PerLift, RankTieBreak, Rules};
pub use validate::{AppealError, RuleViolation, validate_appeal, validate_declaration};
