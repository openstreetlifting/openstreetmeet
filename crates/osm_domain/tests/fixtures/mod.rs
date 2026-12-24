use std::num::NonZeroU8;

use chrono::NaiveDate;
use osm_domain::{
    AttemptId, Declaration, Entry, EntryId, Event, EventId, EventKind, Flight, Judgment, Lift,
    Mass, OrderTieBreak, Override, Rules, Sex, WeightClass,
};

use crate::common::rules;

pub const ALVES: EntryId = EntryId(1);
pub const BAUER: EntryId = EntryId(2);
pub const COSTA: EntryId = EntryId(3);
pub const DUPONT: EntryId = EntryId(4);
pub const EVANS: EntryId = EntryId(5);

pub const FLIGHT_A: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 1,
    letter: 'A',
};
pub const FLIGHT_B: Flight = Flight {
    letter: 'B',
    ..FLIGHT_A
};

/// The final loads in kg, and how many of the three attempts were good.
///
/// Good attempts always come first.
const RESULTS: [(Lift, EntryId, [f64; 3], usize); 20] = [
    (Lift::MuscleUp, ALVES, [15.0, 20.0, 22.5], 2),
    (Lift::MuscleUp, BAUER, [20.0, 25.0, 27.5], 2),
    (Lift::MuscleUp, COSTA, [0.0, 2.5, 2.5], 1),
    (Lift::MuscleUp, DUPONT, [10.0, 15.0, 17.5], 2),
    (Lift::MuscleUp, EVANS, [5.0, 10.0, 12.5], 2),
    (Lift::Pull, ALVES, [55.0, 60.0, 62.5], 2),
    (Lift::Pull, BAUER, [60.0, 65.0, 65.5], 2),
    (Lift::Pull, COSTA, [45.0, 50.0, 52.5], 2),
    (Lift::Pull, DUPONT, [50.0, 55.0, 57.5], 2),
    (Lift::Pull, EVANS, [55.0, 57.5, 60.0], 2),
    (Lift::Dip, ALVES, [95.0, 100.0, 105.0], 2),
    (Lift::Dip, BAUER, [90.0, 95.0, 97.5], 2),
    (Lift::Dip, COSTA, [75.0, 80.0, 80.5], 2),
    (Lift::Dip, DUPONT, [85.0, 85.0, 85.0], 0),
    (Lift::Dip, EVANS, [85.0, 90.0, 92.5], 2),
    (Lift::Squat, ALVES, [170.0, 180.0, 187.5], 2),
    (Lift::Squat, BAUER, [180.0, 190.0, 195.0], 2),
    (Lift::Squat, COSTA, [140.0, 150.0, 155.0], 2),
    (Lift::Squat, DUPONT, [160.0, 170.0, 175.0], 2),
    (Lift::Squat, EVANS, [150.0, 160.0, 165.0], 2),
];

/// A mock meet with hand-computed results.
pub struct ReferenceMeet {
    pub rules: Rules,
    pub entries: Vec<Entry>,
    pub events: Vec<Event>,
}

pub fn reference_meet() -> ReferenceMeet {
    let entries = [
        (ALVES, "Alves", 72.4, FLIGHT_A),
        (BAUER, "Bauer", 72.9, FLIGHT_A),
        (COSTA, "Costa", 68.3, FLIGHT_B),
        (DUPONT, "Dupont", 71.5, FLIGHT_B),
        (EVANS, "Evans", 70.1, FLIGHT_A),
    ]
    .map(|(id, name, bodyweight, flight)| Entry {
        id,
        name: name.to_owned(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(kg(73.0)),
        date_of_birth: NaiveDate::from_ymd_opt(1995, 6, 15).unwrap(),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: Some(kg(bodyweight)),
        flight: Some(flight),
    });

    let mut attempts = Vec::new();
    for (lift, entry, loads, good) in RESULTS {
        let flight = entries
            .iter()
            .find(|other| other.id == entry)
            .unwrap()
            .flight;
        for (index, load) in loads.into_iter().enumerate() {
            let attempt = AttemptId {
                entry,
                lift,
                number: NonZeroU8::new(u8::try_from(index + 1).unwrap()).unwrap(),
            };
            let judgment = if index < good {
                Judgment::GoodLift
            } else {
                Judgment::NoLift { reason: None }
            };
            let order = (lift, flight.unwrap().letter, attempt.number, kg(load));
            attempts.push((order, attempt, judgment));
        }
    }
    attempts.sort_by_key(|&(order, ..)| order);
    let kinds = attempts
        .into_iter()
        .flat_map(|((.., load), attempt, judgment)| attempt_events(attempt, load, judgment));
    let events = (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect();

    ReferenceMeet {
        rules: Rules {
            lifting_order_tie_breaks: vec![OrderTieBreak::PreviousOrder, OrderTieBreak::Bodyweight],
            ..rules([Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat])
        },
        entries: entries.to_vec(),
        events,
    }
}

pub fn kg(value: f64) -> Mass {
    Mass::from_kg(value).unwrap()
}

fn attempt_events(attempt: AttemptId, load: Mass, judgment: Judgment) -> Vec<EventKind> {
    match (attempt.entry, attempt.lift, attempt.number.get()) {
        (EVANS, Lift::Pull, 2) => vec![
            EventKind::Declared(Declaration {
                attempt,
                load: kg(75.5),
                targets_record: false,
            }),
            EventKind::LoadCorrected { attempt, load },
            EventKind::Judged { attempt, judgment },
        ],
        (BAUER, Lift::Pull, 3) => vec![
            EventKind::Declared(Declaration {
                attempt,
                load,
                targets_record: true,
            }),
            EventKind::Judged {
                attempt,
                judgment: Judgment::GoodLift,
            },
            EventKind::JudgmentCorrected { attempt, judgment },
        ],
        (COSTA, Lift::Dip, 3) => vec![
            EventKind::DeclarationForced {
                declaration: Declaration {
                    attempt,
                    load,
                    targets_record: false,
                },
                decision: Override::new("Martin", "Wrong load announced").unwrap(),
            },
            EventKind::Judged { attempt, judgment },
        ],
        _ => vec![
            EventKind::Declared(Declaration {
                attempt,
                load,
                targets_record: false,
            }),
            EventKind::Judged { attempt, judgment },
        ],
    }
}
