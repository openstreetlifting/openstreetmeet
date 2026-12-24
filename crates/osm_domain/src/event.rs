use std::collections::HashMap;
use std::num::NonZeroU8;

use thiserror::Error;

use crate::{EntryId, Format, Lift, Mass};

/// Identifies one attempt of an athlete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttemptId {
    pub entry: EntryId,
    pub lift: Lift,
    /// The attempt number, starting at 1.
    pub number: NonZeroU8,
}

/// Identifies an event across all platforms of a meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId {
    pub platform: u16,
    /// The position of the event in its platform's log.
    pub seq: u32,
}

/// The result of a judged attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judgment {
    GoodLift,
    NoLift {
        /// Why the attempt was refused, as recorded by the table.
        reason: Option<String>,
    },
}

/// An entry in the log of a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: EventId,
    /// Milliseconds since the Unix epoch.
    pub timestamp_ms: i64,
    pub kind: EventKind,
}

/// A load an athlete asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Declaration {
    pub attempt: AttemptId,
    pub load: Mass,
    /// Whether the athlete attempts a record.
    pub record_attempt: bool,
}

/// The head judge's decision to accept a refused declaration.
///
/// # Examples
///
/// ```
/// use osm_domain::{Override, OverrideError};
///
/// let decision = Override::new("Dupont", "Loaders announced the wrong load")?;
/// assert_eq!(decision.official(), "Dupont");
///
/// assert_eq!(Override::new("Dupont", ""), Err(OverrideError::MissingReason));
/// # Ok::<(), OverrideError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Override {
    official: String,
    reason: String,
}

/// An error returned when an [`Override`] is incomplete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OverrideError {
    /// The name of the official is blank.
    #[error("the name of the official is missing")]
    MissingOfficial,
    /// The reason is blank.
    #[error("the reason is missing")]
    MissingReason,
}

impl Override {
    /// Creates an override from the official's name and their reason.
    ///
    /// # Errors
    ///
    /// Returns an error if the name or the reason is blank.
    pub fn new(
        official: impl Into<String>,
        reason: impl Into<String>,
    ) -> Result<Self, OverrideError> {
        let (official, reason) = (official.into(), reason.into());
        if official.trim().is_empty() {
            return Err(OverrideError::MissingOfficial);
        }
        if reason.trim().is_empty() {
            return Err(OverrideError::MissingReason);
        }
        Ok(Self { official, reason })
    }

    /// Returns the name of the official.
    #[must_use]
    pub fn official(&self) -> &str {
        &self.official
    }

    /// Returns the reason given by the official.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

/// What happened in an [`Event`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    /// The athlete declared or changed a load.
    Declared(Declaration),
    /// The head judge accepted a declaration that breaks the rules.
    DeclarationForced {
        declaration: Declaration,
        decision: Override,
    },
    /// The table fixed a mistyped load.
    LoadCorrected { attempt: AttemptId, load: Mass },
    /// The referees judged the attempt.
    Judged {
        attempt: AttemptId,
        judgment: Judgment,
    },
    /// The table fixed a mistyped judgment.
    JudgmentCorrected {
        attempt: AttemptId,
        judgment: Judgment,
    },
}

/// The current state of an attempt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attempt {
    /// The added load, or `None` if not declared.
    pub load: Option<Mass>,
    /// How many times the athlete declared a load.
    pub declarations: usize,
    /// The result, or `None` if not judged.
    pub judgment: Option<Judgment>,
    /// The event that first judged the attempt. Corrections do not change it.
    pub judged_at: Option<EventId>,
}

/// The current state of every attempt of a meet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttemptTable(HashMap<AttemptId, Attempt>);

impl AttemptTable {
    /// Builds the table by replaying the events in id order.
    #[must_use]
    pub fn from_events(events: &[Event]) -> Self {
        let mut events: Vec<_> = events.iter().collect();
        events.sort_unstable_by_key(|event| event.id);

        let mut attempts: HashMap<AttemptId, Attempt> = HashMap::new();
        for event in events {
            match &event.kind {
                EventKind::Declared(declaration)
                | EventKind::DeclarationForced { declaration, .. } => {
                    let attempt = attempts.entry(declaration.attempt).or_default();
                    attempt.load = Some(declaration.load);
                    attempt.declarations += 1;
                }
                EventKind::LoadCorrected { attempt, load } => {
                    attempts.entry(*attempt).or_default().load = Some(*load);
                }
                EventKind::Judged { attempt, judgment } => {
                    let attempt = attempts.entry(*attempt).or_default();
                    attempt.judgment = Some(judgment.clone());
                    attempt.judged_at.get_or_insert(event.id);
                }
                EventKind::JudgmentCorrected { attempt, judgment } => {
                    attempts.entry(*attempt).or_default().judgment = Some(judgment.clone());
                }
            }
        }
        Self(attempts)
    }

    /// Returns the state of an attempt.
    #[must_use]
    pub fn get(&self, id: AttemptId) -> Attempt {
        self.0.get(&id).cloned().unwrap_or_default()
    }

    pub(crate) fn last_declared_before(&self, attempt: AttemptId) -> Option<Attempt> {
        (1..attempt.number.get())
            .rev()
            .filter_map(NonZeroU8::new)
            .map(|number| self.get(AttemptId { number, ..attempt }))
            .find(|attempt| attempt.load.is_some())
    }

    /// Returns the heaviest good attempt of an athlete in a lift.
    #[must_use]
    pub fn best_lift(&self, entry: EntryId, lift: Lift) -> Option<Mass> {
        self.0
            .iter()
            .filter(|(id, attempt)| {
                id.entry == entry && id.lift == lift && attempt.judgment == Some(Judgment::GoodLift)
            })
            .filter_map(|(_, attempt)| attempt.load)
            .max()
    }

    /// Returns the total of an athlete, or `None` if a lift has no good attempt.
    #[must_use]
    pub fn total(&self, entry: EntryId, format: &Format) -> Option<Mass> {
        format
            .lifts()
            .iter()
            .map(|&lift| self.best_lift(entry, lift))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_replay_in_id_order() {
        let attempt = AttemptId {
            entry: EntryId(1),
            lift: Lift::Dip,
            number: NonZeroU8::MIN,
        };
        let judged = Event {
            id: EventId {
                platform: 1,
                seq: 1,
            },
            timestamp_ms: 2_000,
            kind: EventKind::Judged {
                attempt,
                judgment: Judgment::GoodLift,
            },
        };
        let corrected = Event {
            id: EventId {
                platform: 1,
                seq: 2,
            },
            timestamp_ms: 1_000,
            kind: EventKind::JudgmentCorrected {
                attempt,
                judgment: Judgment::NoLift { reason: None },
            },
        };

        let table = AttemptTable::from_events(&[corrected, judged]);
        assert_eq!(
            table.get(attempt).judgment,
            Some(Judgment::NoLift { reason: None })
        );
    }
}
