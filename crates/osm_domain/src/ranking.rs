use std::collections::HashMap;

use crate::{AttemptTable, Entry, EntryId, Rules};

/// Returns the place of every athlete with a total, within their sex, weight
/// class and division.
///
/// Athletes with equal totals share a place. Guests and out-of-class athletes
/// have no place.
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
                .push((entry.id, total));
        }
    }

    let mut places = HashMap::new();
    for class in classes.values() {
        for &(id, total) in class {
            let ahead = class.iter().filter(|&&(_, other)| other > total).count();
            places.insert(id, ahead + 1);
        }
    }
    places
}
