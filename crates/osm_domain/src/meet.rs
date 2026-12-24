use std::num::NonZeroU8;

use chrono::{Datelike, NaiveDate};
use thiserror::Error;

use crate::{Mass, Rules};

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
    /// Limits of 66 and 73 kg give the classes -66, -73 and +73. They can be in
    /// any order, and duplicates are ignored. Without limits, there are no
    /// classes.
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

/// How the age of an athlete is computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeReference {
    /// The age on the day of the meet.
    MeetDate,
    /// The year of the meet minus the year of birth.
    BirthYear,
}

impl AgeReference {
    fn age(self, date_of_birth: NaiveDate, meet_date: NaiveDate) -> Option<u32> {
        match self {
            Self::MeetDate => meet_date.years_since(date_of_birth),
            Self::BirthYear => u32::try_from(meet_date.year() - date_of_birth.year()).ok(),
        }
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
    /// The weigh-in result, or `None` if not weighed yet.
    pub bodyweight: Option<Mass>,
    /// The flight the athlete lifts in, or `None` if not assigned yet.
    pub flight: Option<Flight>,
}

impl Entry {
    /// Returns whether the athlete was weighed outside their weight class,
    /// tolerances included.
    ///
    /// An athlete who is not weighed yet is not out of class.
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
    let age = rules.age_reference.age(entry.date_of_birth, meet_date);
    let accepts_age = division
        .age
        .is_none_or(|range| age.is_some_and(|age| range.contains(age)));
    if accepts_age {
        Ok(())
    } else {
        Err(EntryError::OutsideAgeRange)
    }
}
