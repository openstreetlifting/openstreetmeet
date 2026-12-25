use std::cmp::Ordering;
use std::num::NonZeroU8;

use crate::{Attempt, AttemptId, AttemptTable, Entry, EntryId, Flight, Lift, OrderTieBreak, Rules};

/// Returns the pending attempts of a flight in a lift, in lifting order.
///
/// Sorts the attempts by number, then load. Breaks ties with
/// [`Rules::lifting_order_tie_breaks`], then athlete name and entry id.
///
/// Leaves out attempts that are undeclared, already judged or numbered above
/// [`Rules::attempts_per_lift`].
#[must_use]
pub fn lifting_order(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
    flight: Flight,
    lift: Lift,
) -> Vec<AttemptId> {
    let mut order = Vec::new();
    let mut previous_round = Vec::new();
    for number in (1..=rules.attempts_per_lift.get()).filter_map(NonZeroU8::new) {
        let attempt_id = |entry| AttemptId {
            entry,
            lift,
            number,
        };
        let round: Vec<_> = entries
            .iter()
            .filter(|entry| entry.flight == Some(flight))
            .map(|entry| (entry, attempts.get(attempt_id(entry.id))))
            .collect();

        let pending = pending_order(&round, &rules.lifting_order_tie_breaks, &previous_round);
        order.extend(pending.iter().copied().map(attempt_id));

        previous_round = taken_order(&round);
        previous_round.extend(pending);
    }
    order
}

/// Returns the attempt on the platform, given the lifting order.
///
/// Pass the attempt chosen by the table as `selected` to put it on the platform.
/// If it is `None` or no longer in the order, the first attempt is next. Returns
/// `None` if the order is empty.
#[must_use]
pub fn current_attempt(order: &[AttemptId], selected: Option<AttemptId>) -> Option<AttemptId> {
    selected
        .filter(|attempt| order.contains(attempt))
        .or_else(|| order.first().copied())
}

fn taken_order(round: &[(&Entry, Attempt)]) -> Vec<EntryId> {
    let mut taken: Vec<_> = round
        .iter()
        .filter(|(_, attempt)| attempt.judgment.is_some())
        .map(|(entry, attempt)| (attempt.judged_at, entry.id))
        .collect();
    taken.sort_unstable();
    taken.into_iter().map(|(_, id)| id).collect()
}

fn pending_order(
    round: &[(&Entry, Attempt)],
    tie_breaks: &[OrderTieBreak],
    previous_round: &[EntryId],
) -> Vec<EntryId> {
    let mut pending: Vec<_> = round
        .iter()
        .filter(|(_, attempt)| attempt.judgment.is_none())
        .filter_map(|(entry, attempt)| Some((attempt.load?, *entry)))
        .collect();
    pending.sort_unstable_by(|(load_a, a), (load_b, b)| {
        load_a
            .cmp(load_b)
            .then_with(|| break_tie(a, b, tie_breaks, previous_round))
            .then_with(|| (&a.name, a.id).cmp(&(&b.name, b.id)))
    });
    pending.into_iter().map(|(_, entry)| entry.id).collect()
}

fn break_tie(
    a: &Entry,
    b: &Entry,
    tie_breaks: &[OrderTieBreak],
    previous_round: &[EntryId],
) -> Ordering {
    tie_breaks
        .iter()
        .map(|criterion| match criterion {
            OrderTieBreak::Bodyweight => compare_missing_last(a.bodyweight, b.bodyweight),
            OrderTieBreak::PreviousOrder => {
                let position = |entry: &Entry| previous_round.iter().position(|&id| id == entry.id);
                compare_missing_last(position(a), position(b))
            }
        })
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}

pub fn compare_missing_last<T: Ord + Copy>(a: Option<T>, b: Option<T>) -> Ordering {
    a.is_none().cmp(&b.is_none()).then_with(|| a.cmp(&b))
}
