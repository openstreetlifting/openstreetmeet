use std::num::NonZeroU8;

use crate::{AttemptId, AttemptTable, Entry, Lift, Rules};

/// Returns the attempts still to be judged in a lift, in lifting order.
///
/// Attempts are ordered by round, then by ascending load, then by athlete name.
/// Undeclared attempts are left out.
#[must_use]
pub fn lifting_order(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
    lift: Lift,
) -> Vec<AttemptId> {
    let mut pending = Vec::new();
    for entry in entries {
        for number in 1..=rules.attempts_per_lift.get() {
            let Some(number) = NonZeroU8::new(number) else {
                continue;
            };
            let id = AttemptId {
                entry: entry.id,
                lift,
                number,
            };
            let attempt = attempts.get(id);
            if let (Some(load), None) = (attempt.load, attempt.judgment) {
                pending.push((number, load, &entry.name, id));
            }
        }
    }
    pending.sort_unstable_by_key(|&(number, load, name, id)| (number, load, name, id.entry));
    pending.into_iter().map(|(.., id)| id).collect()
}
