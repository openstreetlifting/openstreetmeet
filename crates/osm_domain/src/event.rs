use std::collections::HashMap;
use std::num::NonZeroU8;

use thiserror::Error;

use crate::record::raised_load;
use crate::{Entry, EntryId, Format, Lift, Mass, Rules};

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
    /// Whether the athlete goes for a record.
    pub targets_record: bool,
}

/// An official's decision, with the reason for it.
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
    /// The officials let the athlete take the attempt again, for example after
    /// a loading error. The attempt keeps its load and waits for a new judgment.
    RetakeGranted {
        attempt: AttemptId,
        decision: Override,
    },
    /// The jury ruled on an athlete's appeal against a no lift.
    Appealed {
        attempt: AttemptId,
        /// Whether the attempt becomes a good lift.
        granted: bool,
    },
    /// The jury changed a judgment without an appeal.
    JudgmentOverridden {
        attempt: AttemptId,
        judgment: Judgment,
        decision: Override,
    },
    /// The organizer changed the rules after the start of the meet.
    RulesChanged {
        /// The complete rules from now on.
        rules: Box<Rules>,
        decision: Override,
    },
}

/// Returns whether the meet has started, which happens when the first attempt
/// is judged.
///
/// After the start, record a rule change as an [`EventKind::RulesChanged`]
/// instead of editing the initial rules.
#[must_use]
pub fn meet_has_started(events: &[Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(event.kind, EventKind::Judged { .. }))
}

/// Returns the rules that currently apply to the meet.
///
/// These are the rules of the last [`EventKind::RulesChanged`], or the initial
/// rules if they never changed.
#[must_use]
pub fn current_rules<'a>(initial: &'a Rules, events: &'a [Event]) -> &'a Rules {
    events
        .iter()
        .filter_map(|event| match &event.kind {
            EventKind::RulesChanged { rules, .. } => Some((event.id, &**rules)),
            _ => None,
        })
        .max_by_key(|&(id, _)| id)
        .map_or(initial, |(_, rules)| rules)
}

/// The current state of an attempt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attempt {
    /// The added load, or `None` if not declared.
    pub load: Option<Mass>,
    /// Whether the athlete goes for a record.
    pub targets_record: bool,
    /// How many times the athlete declared a load.
    pub declarations: usize,
    /// The result, or `None` if not judged.
    pub judgment: Option<Judgment>,
    /// The event that first judged the attempt. Corrections do not change it.
    pub judged_at: Option<EventId>,
    /// The number of appeals the jury rejected.
    pub rejected_appeals: usize,
    /// Whether the jury reversed an earlier attempt since the last declaration.
    ///
    /// The load stays valid, but the athlete may want to change it.
    pub needs_review: bool,
}

/// The current state of every attempt of a meet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttemptTable(HashMap<AttemptId, Attempt>);

impl AttemptTable {
    /// Builds the table by replaying the events in id order.
    ///
    /// Pass the rules the meet started with, not the current ones: each
    /// [`EventKind::RulesChanged`] takes effect when the replay reaches it.
    ///
    /// A pending record attempt is raised by the minimum jump when another
    /// athlete of the same platform, sex, weight class and division has already
    /// lifted its load for a record. It keeps the raised load once judged.
    #[must_use]
    pub fn from_events(entries: &[Entry], initial_rules: &Rules, events: &[Event]) -> Self {
        let mut events: Vec<_> = events.iter().collect();
        events.sort_unstable_by_key(|event| event.id);

        let mut table = Self::default();
        let mut current_rules = initial_rules;
        for event in events {
            if let EventKind::RulesChanged { rules, .. } = &event.kind {
                current_rules = rules;
            }
            table.apply(entries, current_rules, event);
        }
        table.raise_pending_records(entries, current_rules);
        table
    }

    fn apply(&mut self, entries: &[Entry], rules: &Rules, event: &Event) {
        match &event.kind {
            EventKind::Declared(declaration) | EventKind::DeclarationForced { declaration, .. } => {
                let attempt = self.0.entry(declaration.attempt).or_default();
                attempt.load = Some(declaration.load);
                attempt.targets_record = declaration.targets_record;
                attempt.declarations += 1;
                attempt.needs_review = false;
            }
            EventKind::LoadCorrected { attempt, load } => {
                self.0.entry(*attempt).or_default().load = Some(*load);
            }
            EventKind::Judged { attempt, judgment } => {
                let load = raised_load(entries, rules, &self.0, *attempt);
                let attempt = self.0.entry(*attempt).or_default();
                if attempt.judgment.is_none() {
                    attempt.load = load;
                }
                attempt.judgment = Some(judgment.clone());
                attempt.judged_at.get_or_insert(event.id);
                attempt.needs_review = false;
            }
            EventKind::JudgmentCorrected { attempt, judgment } => {
                self.0.entry(*attempt).or_default().judgment = Some(judgment.clone());
            }
            EventKind::RetakeGranted { attempt, .. } => {
                let attempt = self.0.entry(*attempt).or_default();
                attempt.judgment = None;
                attempt.judged_at = None;
            }
            EventKind::Appealed { attempt, granted } => {
                if *granted {
                    self.apply_ruling(*attempt, Judgment::GoodLift);
                } else {
                    self.0.entry(*attempt).or_default().rejected_appeals += 1;
                }
            }
            EventKind::JudgmentOverridden {
                attempt, judgment, ..
            } => self.apply_ruling(*attempt, judgment.clone()),
            EventKind::RulesChanged { .. } => {}
        }
    }

    fn apply_ruling(&mut self, id: AttemptId, ruling: Judgment) {
        let attempt = self.0.entry(id).or_default();
        let was_good = attempt.judgment == Some(Judgment::GoodLift);
        let is_good = ruling == Judgment::GoodLift;
        attempt.judgment = Some(ruling);

        if was_good != is_good
            && let Some(next) = self.next_declared(id)
            && next.judgment.is_none()
        {
            next.needs_review = true;
        }
    }

    fn next_declared(&mut self, id: AttemptId) -> Option<&mut Attempt> {
        self.0
            .iter_mut()
            .filter(|(other, attempt)| {
                other.entry == id.entry
                    && other.lift == id.lift
                    && other.number > id.number
                    && attempt.load.is_some()
            })
            .min_by_key(|(other, _)| other.number)
            .map(|(_, attempt)| attempt)
    }

    fn raise_pending_records(&mut self, entries: &[Entry], rules: &Rules) {
        let raised: Vec<_> = self
            .0
            .iter()
            .filter(|(_, attempt)| attempt.judgment.is_none())
            .map(|(&id, _)| (id, raised_load(entries, rules, &self.0, id)))
            .collect();
        for (id, load) in raised {
            self.0.entry(id).or_default().load = load;
        }
    }

    /// Returns the state of an attempt.
    #[must_use]
    pub fn get(&self, id: AttemptId) -> Attempt {
        self.0.get(&id).cloned().unwrap_or_default()
    }

    pub(crate) fn previous_attempt(&self, attempt: AttemptId) -> Option<Attempt> {
        (1..attempt.number.get())
            .rev()
            .filter_map(NonZeroU8::new)
            .map(|number| self.get(AttemptId { number, ..attempt }))
            .find(|attempt| attempt.load.is_some())
    }

    /// Returns the heaviest good attempt of an athlete in a lift.
    #[must_use]
    pub fn best_lift(&self, entry: EntryId, lift: Lift) -> Option<Mass> {
        self.good_lifts(entry, lift)
            .filter_map(|attempt| attempt.load)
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

    /// Returns the number of appeals an athlete has left.
    ///
    /// Only rejected appeals are used up.
    #[must_use]
    pub fn appeals_left(&self, entry: EntryId, rules: &Rules) -> usize {
        let rejected: usize = self
            .0
            .iter()
            .filter(|(id, _)| id.entry == entry)
            .map(|(_, attempt)| attempt.rejected_appeals)
            .sum();
        rules.appeals_per_athlete.saturating_sub(rejected)
    }

    pub(crate) fn total_reached_at(&self, entry: EntryId, format: &Format) -> Option<EventId> {
        format
            .lifts()
            .iter()
            .filter_map(|&lift| self.best_lift_reached_at(entry, lift))
            .max()
    }

    fn best_lift_reached_at(&self, entry: EntryId, lift: Lift) -> Option<EventId> {
        let best = self.best_lift(entry, lift)?;
        self.good_lifts(entry, lift)
            .filter(|attempt| attempt.load == Some(best))
            .filter_map(|attempt| attempt.judged_at)
            .min()
    }

    fn good_lifts(&self, entry: EntryId, lift: Lift) -> impl Iterator<Item = &Attempt> {
        self.0
            .iter()
            .filter(move |(id, attempt)| {
                id.entry == entry && id.lift == lift && attempt.judgment == Some(Judgment::GoodLift)
            })
            .map(|(_, attempt)| attempt)
    }
}
