use thiserror::Error;

const GRAMS_PER_KG: f64 = 1000.0;
const KG_PER_POUND: f64 = 0.453_592_37;

/// A mass in whole grams, so loads and bodyweights compare exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mass(i32);

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum MassError {
    #[error("{0} kg is not a whole number of grams")]
    NotWholeGrams(f64),
    #[error("{0} kg is out of range")]
    OutOfRange(f64),
}

impl Mass {
    #[must_use]
    pub const fn from_grams(grams: i32) -> Self {
        Self(grams)
    }

    /// Refuses a value finer than a gram rather than rounding it.
    pub fn from_kg(kg: f64) -> Result<Self, MassError> {
        let grams = (kg * GRAMS_PER_KG).round();
        // NaN is in no range, so it is refused here too.
        if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&grams) {
            return Err(MassError::OutOfRange(kg));
        }
        #[expect(clippy::cast_possible_truncation, reason = "whole and in range")]
        let mass = Self(grams as i32);
        #[expect(clippy::float_cmp, reason = "both are the f64 nearest the decimal")]
        if mass.kg() != kg {
            return Err(MassError::NotWholeGrams(kg));
        }
        Ok(mass)
    }

    #[must_use]
    pub const fn grams(self) -> i32 {
        self.0
    }

    #[must_use]
    pub fn kg(self) -> f64 {
        f64::from(self.0) / GRAMS_PER_KG
    }

    /// For display only: loads are entered and stored in kg.
    #[must_use]
    pub fn pounds(self) -> f64 {
        self.kg() / KG_PER_POUND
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
        assert_eq!(
            Mass::from_kg(72.9505),
            Err(MassError::NotWholeGrams(72.9505))
        );
    }

    #[test]
    fn values_outside_the_range_are_refused() {
        for kg in [3_000_000.0, f64::INFINITY, f64::NAN] {
            assert!(matches!(Mass::from_kg(kg), Err(MassError::OutOfRange(_))));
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
