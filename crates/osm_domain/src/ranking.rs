use std::cmp::Ordering;
use std::collections::HashMap;

use crate::order::compare_missing_last;
use crate::{AttemptTable, Entry, EntryId, Mass, RankTieBreak, Rules};

/// Returns the place of every athlete with a total, within their sex, weight
/// class and division.
///
/// Equal totals are separated by [`Rules::ranking_tie_breaks`], and athletes
/// still tied share a place. Guests and out-of-class athletes have no place.
#[must_use]
pub fn class_places(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
) -> HashMap<EntryId, usize> {
    let mut classes: HashMap<_, Vec<_>> = HashMap::new();
    let ranked = entries
        .iter()
        .filter(|entry| !entry.guest && !entry.is_out_of_class(rules));
    for entry in ranked {
        if let Some(total) = attempts.total(entry.id, &rules.format) {
            classes
                .entry((entry.sex, entry.weight_class, &entry.division))
                .or_default()
                .push((entry, total));
        }
    }

    let mut places = HashMap::new();
    for class in classes.values() {
        for &athlete in class {
            let ahead = class
                .iter()
                .filter(|&&other| compare(other, athlete, &rules.ranking_tie_breaks).is_lt())
                .count();
            places.insert(athlete.0.id, ahead + 1);
        }
    }
    places
}

fn compare(
    (a, total_a): (&Entry, Mass),
    (b, total_b): (&Entry, Mass),
    tie_breaks: &[RankTieBreak],
) -> Ordering {
    total_b
        .cmp(&total_a)
        .then_with(|| break_tie(a, b, tie_breaks))
}

fn break_tie(a: &Entry, b: &Entry, tie_breaks: &[RankTieBreak]) -> Ordering {
    tie_breaks
        .iter()
        .map(|criterion| match criterion {
            RankTieBreak::Bodyweight => compare_missing_last(a.bodyweight, b.bodyweight),
        })
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}
