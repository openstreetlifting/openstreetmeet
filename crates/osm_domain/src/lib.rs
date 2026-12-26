//! Domain types and rules for running a streetlifting competition.

mod event;
mod loading;
mod mass;
mod meet;
mod order;
mod presets;
mod proposal;
mod ranking;
mod record;
mod ris;
mod rules;
mod validate;

pub use osl_domain::ris::Edition as RisEdition;

pub use event::{
    Attempt, AttemptId, AttemptTable, Declaration, Event, EventId, EventKind, Judgment, Override,
    OverrideError,
};
pub use loading::{Bar, Color, ImpossibleLoad, Plate, PlateStock, plates_for_bar, plates_for_belt};
pub use mass::{Mass, MassError};
pub use meet::{
    AgeRange, Division, Entry, EntryError, EntryId, Flight, Meet, MeetStarted, Sex, WeightClass,
    WeightClasses, validate_entry,
};
pub use order::{current_attempt, lifting_order};
pub use presets::{Preset, default_preset, presets};
pub use proposal::proposed_load;
pub use ranking::{class_places, cross_class_places};
pub use ris::ris_score;
pub use rules::{
    Format, Lift, LiftRules, OrderTieBreak, PerLift, RankTieBreak, RankingFormula, Rules,
};
pub use validate::{
    AppealError, RuleViolation, RulesError, validate_appeal, validate_declaration, validate_rules,
};
