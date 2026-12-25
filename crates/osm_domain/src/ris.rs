use osl_domain::Gender;
use osl_domain::ris;
use rust_decimal::Decimal;

use crate::{Mass, RisEdition, Sex};

/// Returns the RIS score of a total, rounded to two decimals.
///
/// The score compares athletes of different bodyweights. It is the same as on
/// openstreetlifting.org for the same edition. Compare only scores of the same
/// edition.
///
/// Returns `None` for [`Sex::Mx`], which has no RIS formula. Pass a total of all
/// four lifts: this does not check it.
///
/// # Examples
///
/// ```
/// use osm_domain::{Mass, MassError, RisEdition, Sex, ris_score};
///
/// let bodyweight = Mass::from_kg(91.7)?;
/// let total = Mass::from_kg(586.5)?;
/// let score = ris_score(bodyweight, total, Sex::M, RisEdition::V2024);
///
/// assert_eq!(score.unwrap().to_string(), "113.43");
/// # Ok::<(), MassError>(())
/// ```
#[must_use]
pub fn ris_score(bodyweight: Mass, total: Mass, sex: Sex, edition: RisEdition) -> Option<Decimal> {
    let gender = match sex {
        Sex::F => Gender::F,
        Sex::M => Gender::M,
        Sex::Mx => return None,
    };
    Some(ris::compute(
        kilograms(bodyweight),
        kilograms(total),
        gender,
        edition,
    ))
}

fn kilograms(mass: Mass) -> Decimal {
    Decimal::new(mass.grams().into(), 3)
}
