use std::collections::HashMap;
use std::num::NonZeroU8;

use osm_domain::{
    AttemptId, AttemptTable, EntryId, Event, EventId, EventKind, Format, Judgment, Lift, Rules,
};

#[test]
fn full_total() {
    let format = Format::new([Lift::Squat, Lift::Dip, Lift::Pull, Lift::MuscleUp]).unwrap();
    assert_eq!(
        format.lifts(),
        [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat]
    );
}

#[test]
fn single_lift_meet() {
    let format = Format::new([Lift::Pull]).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull]);
}

#[test]
fn pull_and_dip_meet() {
    let format = Format::new([Lift::Dip, Lift::Pull]).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull, Lift::Dip]);
}

#[test]
fn format_without_lifts() {
    assert_eq!(Format::new([]), None);
}

#[test]
fn edited_no_lift_reasons() {
    let mut rules = Rules {
        format: Format::new([Lift::Dip]).unwrap(),
        attempts_per_lift: NonZeroU8::new(3).unwrap(),
        no_lift_reasons: HashMap::from([(Lift::Dip, vec!["Depth".to_owned()])]),
        lifting_order_tie_breaks: Vec::new(),
    };
    let attempt = AttemptId {
        entry: EntryId(1),
        lift: Lift::Dip,
        number: NonZeroU8::MIN,
    };
    let judgment = Judgment::NoLift {
        reason: rules.no_lift_reasons[&Lift::Dip].first().cloned(),
    };
    let events = [Event {
        id: EventId {
            platform: 1,
            seq: 1,
        },
        timestamp_ms: 0,
        kind: EventKind::Judged { attempt, judgment },
    }];

    rules
        .no_lift_reasons
        .insert(Lift::Dip, vec!["Shoulder depth".to_owned()]);

    assert_eq!(
        AttemptTable::from_events(&events).get(attempt).judgment,
        Some(Judgment::NoLift {
            reason: Some("Depth".to_owned())
        })
    );
}
