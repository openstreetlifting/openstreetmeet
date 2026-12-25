use std::iter::Sum;
use std::ops::{Add, Sub};

use thiserror::Error;

const GRAMS_PER_KG: f64 = 1000.0;
const KG_PER_POUND: f64 = 0.453_592_37;

/// A mass with gram precision.
///
/// # Examples
///
/// ```
/// use osm_domain::Mass;
///
/// let bodyweight = Mass::from_kg(72.95)?;
/// assert_eq!(bodyweight.grams(), 72_950);
/// # Ok::<(), osm_domain::MassError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mass(i32);

/// An error returned when a value is not a valid [`Mass`].
#[derive(Debug, Clone, Copy, PartialEq, Error)]
#[error("{0} kg is not a valid mass")]
pub struct MassError(f64);

impl Mass {
    /// Creates a mass from a number of grams.
    #[must_use]
    pub const fn from_grams(grams: i32) -> Self {
        Self(grams)
    }

    /// Creates a mass from a number of kilograms.
    ///
    /// # Errors
    ///
    /// Returns an error if `kg` is out of range or more precise than a gram.
    pub fn from_kg(kg: f64) -> Result<Self, MassError> {
        #[expect(clippy::cast_possible_truncation)]
        let mass = Self((kg * GRAMS_PER_KG).round() as i32);
        #[expect(clippy::float_cmp)]
        if mass.kg() == kg {
            Ok(mass)
        } else {
            Err(MassError(kg))
        }
    }

    /// Returns the mass in grams.
    #[must_use]
    pub const fn grams(self) -> i32 {
        self.0
    }

    /// Returns the mass in kilograms.
    #[must_use]
    pub fn kg(self) -> f64 {
        f64::from(self.0) / GRAMS_PER_KG
    }

    /// Returns the mass in pounds.
    ///
    /// Use it for display only: the result is approximate.
    #[must_use]
    pub fn pounds(self) -> f64 {
        self.kg() / KG_PER_POUND
    }
}

impl Add for Mass {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Mass {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Sum for Mass {
    fn sum<I: Iterator<Item = Self>>(masses: I) -> Self {
        Self(masses.map(Self::grams).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodyweight_round_trips_through_kg() {
        let mass = Mass::from_kg(72.95).unwrap();
        assert_eq!(mass.grams(), 72_950);
        assert_eq!(Mass::from_kg(mass.kg()), Ok(mass));
    }

    #[test]
    fn zero_is_a_valid_load() {
        assert_eq!(Mass::from_kg(0.0), Ok(Mass::from_grams(0)));
    }

    #[test]
    fn finer_than_a_gram_is_refused() {
        assert_eq!(Mass::from_kg(72.9505), Err(MassError(72.9505)));
    }

    #[test]
    fn values_outside_the_range_are_refused() {
        for kg in [3_000_000.0, f64::INFINITY, f64::NAN] {
            assert!(Mass::from_kg(kg).is_err());
        }
    }

    #[test]
    fn kg_convert_to_pounds_for_display() {
        assert_eq!(
            format!("{:.2}", Mass::from_grams(100_000).pounds()),
            "220.46"
        );
    }
}
