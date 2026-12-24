use std::cmp::Ordering;
use std::collections::HashMap;

use crate::order::compare_missing_last;
use crate::{AttemptTable, Entry, EntryId, EventId, Mass, RankTieBreak, Rules};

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
                .push(Contender {
                    entry,
                    total,
                    total_reached_at: attempts.total_reached_at(entry.id, &rules.format),
                });
        }
    }

    let mut places = HashMap::new();
    for class in classes.values() {
        for &contender in class {
            let ahead = class
                .iter()
                .filter(|&&other| compare(other, contender, &rules.ranking_tie_breaks).is_lt())
                .count();
            places.insert(contender.entry.id, ahead + 1);
        }
    }
    places
}

#[derive(Clone, Copy)]
struct Contender<'a> {
    entry: &'a Entry,
    total: Mass,
    total_reached_at: Option<EventId>,
}

fn compare(a: Contender, b: Contender, tie_breaks: &[RankTieBreak]) -> Ordering {
    b.total
        .cmp(&a.total)
        .then_with(|| break_tie(a, b, tie_breaks))
}

fn break_tie(a: Contender, b: Contender, tie_breaks: &[RankTieBreak]) -> Ordering {
    tie_breaks
        .iter()
        .map(|criterion| match criterion {
            RankTieBreak::Bodyweight => {
                compare_missing_last(a.entry.bodyweight, b.entry.bodyweight)
            }
            RankTieBreak::FirstToReachTotal => {
                compare_same_platform(a.total_reached_at, b.total_reached_at)
            }
        })
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}

fn compare_same_platform(a: Option<EventId>, b: Option<EventId>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) if a.platform == b.platform => a.seq.cmp(&b.seq),
        _ => Ordering::Equal,
    }
}
