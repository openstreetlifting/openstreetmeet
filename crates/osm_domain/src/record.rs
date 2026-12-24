use std::collections::HashMap;

use crate::{Attempt, AttemptId, Entry, EntryId, Judgment, Mass, Rules};

pub fn raised_load(
    entries: &[Entry],
    rules: &Rules,
    attempts: &HashMap<AttemptId, Attempt>,
    id: AttemptId,
) -> Option<Mass> {
    let attempt = attempts.get(&id)?;
    let declared = attempt.load?;
    if !attempt.record_attempt {
        return Some(declared);
    }

    let mut records: Vec<_> = attempts
        .iter()
        .filter(|(other, attempt)| {
            other.lift == id.lift
                && attempt.record_attempt
                && attempt.judgment == Some(Judgment::GoodLift)
                && compete_for_same_record(entries, other.entry, id.entry)
        })
        .filter_map(|(_, attempt)| attempt.load)
        .collect();
    records.sort_unstable();

    let minimum_jump = rules.lifts[id.lift].minimum_jump;
    Some(records.into_iter().fold(declared, |load, record| {
        if load == record {
            load + minimum_jump
        } else {
            load
        }
    }))
}

fn compete_for_same_record(entries: &[Entry], a: EntryId, b: EntryId) -> bool {
    let find = |id| entries.iter().find(|entry| entry.id == id);
    let (Some(a), Some(b)) = (find(a), find(b)) else {
        return false;
    };
    let platform = |entry: &Entry| entry.flight.map(|flight| flight.platform);
    a.id != b.id
        && a.sex == b.sex
        && a.weight_class == b.weight_class
        && a.division == b.division
        && platform(a) == platform(b)
}
