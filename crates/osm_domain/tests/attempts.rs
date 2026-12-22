use std::num::NonZeroU8;

use osm_domain::{
    Attempt, AttemptId, AttemptTable, EntryId, Event, EventId, EventKind, Judgment, Lift, Mass,
};

const fn attempt(lift: Lift, number: u8) -> AttemptId {
    AttemptId {
        entry: EntryId(1),
        lift,
        number: NonZeroU8::new(number).unwrap(),
    }
}

fn log(kinds: impl IntoIterator<Item = EventKind>) -> Vec<Event> {
    (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect()
}

#[test]
fn undo_a_judgment() {
    let dip = attempt(Lift::Dip, 1);
    let load = Mass::from_grams(40_000);
    let events = log([
        EventKind::Declared { attempt: dip, load },
        EventKind::Judged {
            attempt: dip,
            judgment: Judgment::GoodLift,
        },
        EventKind::JudgmentCorrected {
            attempt: dip,
            judgment: Judgment::NoLift,
        },
    ]);

    assert_eq!(
        AttemptTable::from_events(&events).get(dip),
        Attempt {
            load: Some(load),
            judgment: Some(Judgment::NoLift),
        }
    );
}

#[test]
fn undeclared_attempt() {
    let events = log([EventKind::Declared {
        attempt: attempt(Lift::Pull, 1),
        load: Mass::from_grams(50_000),
    }]);

    let second_pull = AttemptTable::from_events(&events).get(attempt(Lift::Pull, 2));
    assert_eq!(second_pull.load, None);
}

#[test]
fn mistyped_load() {
    let squat = attempt(Lift::Squat, 3);
    let events = log([
        EventKind::Declared {
            attempt: squat,
            load: Mass::from_grams(190_000),
        },
        EventKind::LoadCorrected {
            attempt: squat,
            load: Mass::from_grams(180_000),
        },
    ]);

    let squat = AttemptTable::from_events(&events).get(squat);
    assert_eq!(squat.load, Some(Mass::from_grams(180_000)));
}
