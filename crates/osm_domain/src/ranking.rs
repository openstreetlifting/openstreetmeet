use std::collections::HashMap;

use crate::{AttemptTable, Entry, EntryId, Format};

/// Returns the place of every athlete with a total, within their sex, weight
/// class and division.
///
/// Athletes with equal totals share a place.
#[must_use]
pub fn class_places(
    entries: &[Entry],
    attempts: &AttemptTable,
    format: &Format,
) -> HashMap<EntryId, usize> {
    let mut classes: HashMap<_, Vec<_>> = HashMap::new();
    for entry in entries {
        if let Some(total) = attempts.total(entry.id, format) {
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
