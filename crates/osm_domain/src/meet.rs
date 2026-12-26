use std::num::NonZeroU8;

use chrono::NaiveDate;
use thiserror::Error;

use crate::{AttemptTable, Event, EventKind, Inventory, Mass, Rules};

/// A meet: its rules, its entries, its inventory and the log of what happened.
///
/// The log is append-only. To fix a mistake, record an
/// [`EventKind::LoadCorrected`] or [`EventKind::JudgmentCorrected`].
///
/// # Examples
///
/// ```
/// use osm_domain::{Bar, Inventory, Mass, Meet, MeetStarted, default_preset};
///
/// let inventory = Inventory {
///     bar: Bar {
///         weight: Mass::from_grams(20_000),
///         collars: Mass::from_grams(5_000),
///     },
///     plates: Vec::new(),
/// };
/// let mut meet = Meet::new(default_preset().rules, Vec::new(), inventory);
///
/// let mut rules = meet.rules().clone();
/// rules.appeals_per_athlete = 2;
/// meet.set_rules(rules)?;
///
/// assert_eq!(meet.rules().appeals_per_athlete, 2);
/// # Ok::<(), MeetStarted>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meet {
    /// The athletes entered in the meet.
    pub entries: Vec<Entry>,
    /// The bar and plates used to load the lifts.
    pub inventory: Inventory,
    initial_rules: Rules,
    events: Vec<Event>,
}

impl Meet {
    /// Creates a meet with an empty log.
    #[must_use]
    pub const fn new(rules: Rules, entries: Vec<Entry>, inventory: Inventory) -> Self {
        Self {
            entries,
            inventory,
            initial_rules: rules,
            events: Vec::new(),
        }
    }

    /// Returns the rules that currently apply.
    #[must_use]
    pub fn rules(&self) -> &Rules {
        self.events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::RulesChanged { rules, .. } => Some((event.id, rules.as_ref())),
                _ => None,
            })
            .max_by_key(|&(id, _)| id)
            .map_or(&self.initial_rules, |(_, rules)| rules)
    }

    /// Replaces the rules of a meet that has not started.
    ///
    /// To change the rules after the start, record an
    /// [`EventKind::RulesChanged`].
    ///
    /// # Errors
    ///
    /// Returns [`MeetStarted`] if the meet [has started](Self::has_started).
    pub fn set_rules(&mut self, rules: Rules) -> Result<(), MeetStarted> {
        if self.has_started() {
            return Err(MeetStarted);
        }
        self.initial_rules = rules;
        Ok(())
    }

    /// Returns whether the meet has started.
    ///
    /// A meet starts with its first judged attempt or recorded rule change.
    #[must_use]
    pub fn has_started(&self) -> bool {
        self.events.iter().any(|event| {
            matches!(
                event.kind,
                EventKind::Judged { .. } | EventKind::RulesChanged { .. }
            )
        })
    }

    /// Returns the log, in the order the events were recorded.
    #[must_use]
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Adds an event to the log.
    pub fn record(&mut self, event: Event) {
        self.events.push(event);
    }

    /// Computes the current state of every attempt.
    ///
    /// Raises a pending record attempt by the minimum jump when another athlete
    /// of the same platform, sex, weight class and division has already lifted
    /// its load for a record. The attempt keeps the raised load after the
    /// referees judge it.
    ///
    /// This replays the whole log, so reuse the result until the meet changes.
    #[must_use]
    pub fn attempts(&self) -> AttemptTable {
        AttemptTable::from_events(&self.entries, &self.initial_rules, &self.events)
    }
}

/// An error returned when replacing the rules of a meet that has started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the meet has started: rule changes must be recorded")]
pub struct MeetStarted;

/// Identifies an athlete's entry in a meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryId(pub u32);

/// The sex category an athlete competes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sex {
    M,
    F,
    Mx,
}

/// A bodyweight category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeightClass {
    /// Up to and including a bodyweight, such as -73 kg.
    UpTo(Mass),
    /// Above a bodyweight, such as +101 kg.
    Over(Mass),
}

/// The weight classes of a sex.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeightClasses(Vec<Mass>);

impl WeightClasses {
    /// Creates the classes separated by the given limits.
    ///
    /// Limits of 66 and 73 kg give the classes -66, -73 and +73. Pass them in any
    /// order, with or without duplicates. An empty list gives no classes.
    ///
    /// # Examples
    ///
    /// ```
    /// use osm_domain::{Mass, WeightClass, WeightClasses};
    ///
    /// let [light, heavy] = [66_000, 73_000].map(Mass::from_grams);
    /// let classes = WeightClasses::new([heavy, light]);
    ///
    /// assert!(classes.iter().eq([
    ///     WeightClass::UpTo(light),
    ///     WeightClass::UpTo(heavy),
    ///     WeightClass::Over(heavy),
    /// ]));
    /// ```
    #[must_use]
    pub fn new(limits: impl IntoIterator<Item = Mass>) -> Self {
        let mut limits: Vec<_> = limits.into_iter().collect();
        limits.sort_unstable();
        limits.dedup();
        Self(limits)
    }

    /// Returns the classes, from the lightest to the heaviest.
    pub fn iter(&self) -> impl Iterator<Item = WeightClass> {
        let open = self.0.last().copied().map(WeightClass::Over);
        self.0.iter().copied().map(WeightClass::UpTo).chain(open)
    }

    fn lower_limit(&self, class: WeightClass) -> Option<Mass> {
        match class {
            WeightClass::UpTo(limit) => self.0.iter().copied().rfind(|&below| below < limit),
            WeightClass::Over(limit) => Some(limit),
        }
    }
}

/// A group of athletes ranked together, such as Open or Master.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Division {
    pub name: String,
    /// The ages allowed in the division, or `None` if it has no age restriction.
    pub age: Option<AgeRange>,
}

/// A range of ages, in years.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgeRange {
    /// The minimum age, inclusive.
    pub min: u8,
    /// The maximum age, exclusive, or `None` if there is no maximum.
    ///
    /// With a maximum of 35, an athlete aged 34 is in the range and one aged 35
    /// is not.
    pub max: Option<u8>,
}

impl AgeRange {
    fn contains(self, age: u32) -> bool {
        age >= u32::from(self.min) && self.max.is_none_or(|max| age < u32::from(max))
    }
}

/// A group of athletes who lift together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Flight {
    /// The day of the meet, starting at 1.
    pub day: NonZeroU8,
    pub platform: u16,
    pub letter: char,
}

/// An athlete's entry in a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: EntryId,
    pub name: String,
    pub sex: Sex,
    pub date_of_birth: NaiveDate,
    pub weight_class: WeightClass,
    /// The name of the athlete's division.
    pub division: String,
    /// Whether the athlete is a guest, which leaves them unranked in the meet.
    pub guest: bool,
    /// The weigh-in result, or `None` before the weigh-in.
    pub bodyweight: Option<Mass>,
    /// The flight the athlete lifts in, or `None` if they have no flight yet.
    pub flight: Option<Flight>,
}

impl Entry {
    /// Returns whether the athlete's bodyweight is outside their weight class,
    /// tolerances included.
    ///
    /// Returns `false` before the weigh-in.
    #[must_use]
    pub fn is_out_of_class(&self, rules: &Rules) -> bool {
        self.bodyweight.is_some_and(|bodyweight| {
            self.is_too_heavy(bodyweight, rules) || self.is_too_light(bodyweight, rules)
        })
    }

    fn is_too_heavy(&self, bodyweight: Mass, rules: &Rules) -> bool {
        match self.weight_class {
            WeightClass::UpTo(limit) => bodyweight > limit + rules.upper_tolerance,
            WeightClass::Over(_) => false,
        }
    }

    fn is_too_light(&self, bodyweight: Mass, rules: &Rules) -> bool {
        let lower_limit = rules
            .weight_classes
            .get(&self.sex)
            .and_then(|classes| classes.lower_limit(self.weight_class));
        match (lower_limit, rules.lower_tolerance) {
            (Some(limit), Some(tolerance)) => bodyweight <= limit - tolerance,
            _ => false,
        }
    }
}

/// The reason an entry does not fit the meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EntryError {
    /// The meet does not define the weight class for the athlete's sex.
    #[error("the meet has no such weight class for this sex")]
    UnknownWeightClass,
    /// The meet does not define the division.
    #[error("the meet has no such division")]
    UnknownDivision,
    /// The athlete's age is outside the age range of the division.
    #[error("the athlete's age is outside the age range of the division")]
    OutsideAgeRange,
}

/// Checks that an athlete may compete in the category they entered.
///
/// # Errors
///
/// Returns an error if the rules do not define the weight class or the division,
/// or if the division does not accept the athlete's age on `meet_date`.
pub fn validate_entry(
    entry: &Entry,
    rules: &Rules,
    meet_date: NaiveDate,
) -> Result<(), EntryError> {
    let has_class = rules
        .weight_classes
        .get(&entry.sex)
        .is_some_and(|classes| classes.iter().any(|class| class == entry.weight_class));
    if !has_class {
        return Err(EntryError::UnknownWeightClass);
    }

    let division = rules
        .divisions
        .iter()
        .find(|division| division.name == entry.division)
        .ok_or(EntryError::UnknownDivision)?;
    let age = meet_date.years_since(entry.date_of_birth);
    let accepts_age = division
        .age
        .is_none_or(|range| age.is_some_and(|age| range.contains(age)));
    if accepts_age {
        Ok(())
    } else {
        Err(EntryError::OutsideAgeRange)
    }
}
