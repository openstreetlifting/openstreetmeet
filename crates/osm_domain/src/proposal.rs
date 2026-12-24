use crate::{AttemptId, AttemptTable, Judgment, Mass, Rules};

/// Returns the load to suggest for an attempt the athlete has not declared.
///
/// This is the load of the last attempt declared before it, plus the minimum
/// jump if that attempt was a good lift. Returns `None` if the attempt is
/// already declared, is beyond [`Rules::attempts_per_lift`], or has no judged
/// attempt to follow.
#[must_use]
pub fn proposed_load(attempts: &AttemptTable, rules: &Rules, attempt: AttemptId) -> Option<Mass> {
    if attempt.number > rules.attempts_per_lift || attempts.get(attempt).load.is_some() {
        return None;
    }
    let previous = attempts.last_declared_before(attempt)?;
    let load = previous.load?;
    match previous.judgment? {
        Judgment::GoodLift => Some(load + rules.lifts[attempt.lift].minimum_jump),
        Judgment::NoLift { .. } => Some(load),
    }
}
