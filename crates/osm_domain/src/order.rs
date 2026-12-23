use std::num::NonZeroU8;

use crate::{AttemptId, AttemptTable, Entry, Lift, Mass, Rules};

/// Returns the pending attempts of a lift, in lifting order.
///
/// Attempts are sorted by number, then load, then athlete name and entry id.
/// Attempts that are undeclared, already judged or numbered above
/// [`Rules::attempts_per_lift`] are left out.
#[must_use]
pub fn lifting_order(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
    lift: Lift,
) -> Vec<AttemptId> {
    let mut pending: Vec<_> = entries
        .iter()
        .flat_map(|entry| pending_attempts(entry, attempts, rules, lift))
        .collect();
    pending.sort_unstable_by_key(|attempt| {
        let AttemptId { number, entry, .. } = attempt.id;
        (number, attempt.load, attempt.athlete_name, entry)
    });
    pending.into_iter().map(|attempt| attempt.id).collect()
}

struct PendingAttempt<'a> {
    id: AttemptId,
    load: Mass,
    athlete_name: &'a str,
}

fn pending_attempts<'a>(
    entry: &'a Entry,
    attempts: &AttemptTable,
    rules: &Rules,
    lift: Lift,
) -> impl Iterator<Item = PendingAttempt<'a>> {
    (1..=rules.attempts_per_lift.get())
        .filter_map(NonZeroU8::new)
        .filter_map(move |number| {
            let id = AttemptId {
                entry: entry.id,
                lift,
                number,
            };
            let attempt = attempts.get(id);
            let load = attempt.load?;
            attempt.judgment.is_none().then_some(PendingAttempt {
                id,
                load,
                athlete_name: &entry.name,
            })
        })
}
