use std::cmp::Ordering;
use std::num::NonZeroU8;

use thiserror::Error;

use crate::{AttemptId, AttemptTable, LiftRules, Mass, Rules};

/// The rule a refused declaration breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RuleViolation {
    /// The attempt is beyond the attempts allowed per lift.
    #[error("only {maximum} attempts per lift are allowed")]
    TooManyAttempts { maximum: NonZeroU8 },
    /// The load is below the minimum opener of the lift.
    #[error("the minimum opener is {} kg", .minimum.kg())]
    BelowMinimumOpener { minimum: Mass },
    /// The load is below the previous one, and the rules forbid it.
    #[error("the load cannot go below the previous {} kg", .previous.kg())]
    LoadDecrease { previous: Mass },
    /// The increase from the previous load is smaller than the minimum jump.
    #[error("the minimum jump is {} kg", .minimum.kg())]
    JumpTooSmall { minimum: Mass },
}

/// Checks that an athlete may declare a load for an attempt.
///
/// The load is compared with the last load declared for an earlier attempt of
/// the same lift. Repeating that load is always allowed.
///
/// # Errors
///
/// Returns the first rule the declaration breaks.
pub fn validate_declaration(
    rules: &Rules,
    attempts: &AttemptTable,
    attempt: AttemptId,
    load: Mass,
) -> Result<(), RuleViolation> {
    if attempt.number > rules.attempts_per_lift {
        return Err(RuleViolation::TooManyAttempts {
            maximum: rules.attempts_per_lift,
        });
    }

    let LiftRules {
        minimum_opener,
        minimum_jump,
    } = rules.lifts[attempt.lift];
    if load < minimum_opener {
        return Err(RuleViolation::BelowMinimumOpener {
            minimum: minimum_opener,
        });
    }

    let Some(previous) = previous_load(attempts, attempt) else {
        return Ok(());
    };
    match load.cmp(&previous) {
        Ordering::Less if !rules.decrease_allowed => Err(RuleViolation::LoadDecrease { previous }),
        Ordering::Greater if load < previous + minimum_jump => Err(RuleViolation::JumpTooSmall {
            minimum: minimum_jump,
        }),
        _ => Ok(()),
    }
}

fn previous_load(attempts: &AttemptTable, attempt: AttemptId) -> Option<Mass> {
    (1..attempt.number.get())
        .rev()
        .filter_map(NonZeroU8::new)
        .find_map(|number| attempts.get(AttemptId { number, ..attempt }).load)
}
