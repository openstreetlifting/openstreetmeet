use std::collections::HashMap;
use std::num::NonZeroU8;

use osm_domain::{
    AttemptId, AttemptTable, Entry, EntryId, Event, EventId, EventKind, Flight, Format, Lift, Mass,
    Rules, Sex, WeightClass, lifting_order,
};

const FLIGHT: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 2,
    letter: 'B',
};

const OPENER: AttemptId = AttemptId {
    entry: EntryId(1),
    lift: Lift::Pull,
    number: NonZeroU8::MIN,
};

/// Returns the pull order of a flight for one athlete assigned to `assigned`.
fn order(assigned: Option<Flight>, flight: Flight) -> Vec<AttemptId> {
    let entry = Entry {
        id: EntryId(1),
        name: "Alves".to_owned(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        division: "Open".to_owned(),
        bodyweight: None,
        flight: assigned,
    };
    let rules = Rules {
        format: Format::new([Lift::Pull]).unwrap(),
        attempts_per_lift: NonZeroU8::new(3).unwrap(),
        no_lift_reasons: HashMap::new(),
        lifting_order_tie_breaks: Vec::new(),
    };
    let attempts = AttemptTable::from_events(&[Event {
        id: EventId {
            platform: 2,
            seq: 1,
        },
        timestamp_ms: 0,
        kind: EventKind::Declared {
            attempt: OPENER,
            load: Mass::from_grams(50_000),
        },
    }]);
    lifting_order(&[entry], &attempts, &rules, flight, Lift::Pull)
}

#[test]
fn entry_placed_in_a_flight() {
    assert_eq!(order(Some(FLIGHT), FLIGHT), [OPENER]);

    let next_day = NonZeroU8::new(2).unwrap();
    for other in [
        Flight {
            day: next_day,
            ..FLIGHT
        },
        Flight {
            platform: 1,
            ..FLIGHT
        },
        Flight {
            letter: 'A',
            ..FLIGHT
        },
    ] {
        assert_eq!(order(Some(FLIGHT), other), []);
    }
}

#[test]
fn entry_without_a_flight() {
    assert_eq!(order(None, FLIGHT), []);
}
