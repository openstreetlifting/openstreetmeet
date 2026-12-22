//! Streetlifting competition rules: attempts, lifting order, totals,
//! rankings and loading, computed from a meet's rules and its event log.
//! Pure: no file, network or clock access.

mod mass;

pub use mass::{Mass, MassError};
