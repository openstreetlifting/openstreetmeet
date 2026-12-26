use std::num::NonZeroU8;

use chrono::NaiveDate;
use osm_domain::{
    AttemptId, Declaration, Entry, EntryId, Event, EventId, EventKind, Flight, Judgment, Lift,
    Mass, OrderTieBreak, Override, RankTieBreak, Rules, Sex, WeightClass,
};

use crate::common::rules;

pub const ALVES: EntryId = EntryId(1);
pub const BAUER: EntryId = EntryId(2);
pub const COSTA: EntryId = EntryId(3);
pub const DUPONT: EntryId = EntryId(4);
pub const EVANS: EntryId = EntryId(5);
pub const FAURE: EntryId = EntryId(6);
pub const GARCIA: EntryId = EntryId(7);
pub const HOFFMANN: EntryId = EntryId(8);
pub const IVANOV: EntryId = EntryId(9);

pub const FLIGHT_A: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 1,
    letter: 'A',
};
pub const FLIGHT_B: Flight = Flight {
    letter: 'B',
    ..FLIGHT_A
};
pub const FLIGHT_C: Flight = Flight {
    letter: 'C',
    ..FLIGHT_A
};

/// The final loads in kg, and how many of the three attempts were good.
///
/// Good attempts always come first.
const RESULTS: [(Lift, EntryId, [f64; 3], usize); 36] = [
    (Lift::MuscleUp, ALVES, [15.0, 20.0, 22.5], 2),
    (Lift::MuscleUp, BAUER, [20.0, 25.0, 27.5], 2),
    (Lift::MuscleUp, COSTA, [0.0, 2.5, 2.5], 1),
    (Lift::MuscleUp, DUPONT, [10.0, 15.0, 17.5], 2),
    (Lift::MuscleUp, EVANS, [5.0, 10.0, 12.5], 2),
    (Lift::MuscleUp, FAURE, [25.0, 30.0, 32.5], 2),
    (Lift::MuscleUp, GARCIA, [20.0, 25.0, 27.5], 2),
    (Lift::MuscleUp, HOFFMANN, [30.0, 35.0, 37.5], 2),
    (Lift::MuscleUp, IVANOV, [27.5, 32.5, 35.0], 2),
    (Lift::Pull, ALVES, [55.0, 60.0, 62.5], 2),
    (Lift::Pull, BAUER, [60.0, 65.0, 65.5], 2),
    (Lift::Pull, COSTA, [45.0, 50.0, 52.5], 2),
    (Lift::Pull, DUPONT, [50.0, 55.0, 57.5], 2),
    (Lift::Pull, EVANS, [55.0, 57.5, 60.0], 2),
    (Lift::Pull, FAURE, [70.0, 75.0, 77.5], 2),
    (Lift::Pull, GARCIA, [75.0, 80.0, 82.5], 2),
    (Lift::Pull, HOFFMANN, [80.0, 85.0, 87.5], 2),
    (Lift::Pull, IVANOV, [77.5, 82.5, 85.0], 2),
    (Lift::Dip, ALVES, [95.0, 100.0, 105.0], 3),
    (Lift::Dip, BAUER, [90.0, 95.0, 106.25], 3),
    (Lift::Dip, COSTA, [75.0, 80.0, 80.5], 2),
    (Lift::Dip, DUPONT, [85.0, 85.0, 85.0], 0),
    (Lift::Dip, EVANS, [85.0, 90.0, 92.5], 2),
    (Lift::Dip, FAURE, [115.0, 120.0, 122.5], 2),
    (Lift::Dip, GARCIA, [120.0, 125.0, 127.5], 2),
    (Lift::Dip, HOFFMANN, [125.0, 130.0, 132.5], 2),
    (Lift::Dip, IVANOV, [122.5, 127.5, 130.0], 2),
    (Lift::Squat, ALVES, [175.0, 187.5, 202.5], 3),
    (Lift::Squat, BAUER, [180.0, 190.0, 195.0], 2),
    (Lift::Squat, COSTA, [140.0, 150.0, 155.0], 2),
    (Lift::Squat, DUPONT, [160.0, 170.0, 175.0], 2),
    (Lift::Squat, EVANS, [150.0, 160.0, 165.0], 2),
    (Lift::Squat, FAURE, [215.0, 225.0, 230.0], 2),
    (Lift::Squat, GARCIA, [210.0, 220.0, 227.5], 2),
    (Lift::Squat, HOFFMANN, [230.0, 240.0, 245.0], 2),
    (Lift::Squat, IVANOV, [222.5, 232.5, 237.5], 2),
];

/// A mock meet with hand-computed results.
pub struct ReferenceMeet {
    pub rules: Rules,
    pub entries: Vec<Entry>,
    pub events: Vec<Event>,
}

pub fn reference_meet() -> ReferenceMeet {
    let entries = [
        (ALVES, "Alves", 73.0, 72.4, FLIGHT_A),
        (BAUER, "Bauer", 73.0, 72.9, FLIGHT_A),
        (COSTA, "Costa", 73.0, 68.3, FLIGHT_B),
        (DUPONT, "Dupont", 73.0, 71.5, FLIGHT_B),
        (EVANS, "Evans", 73.0, 70.1, FLIGHT_A),
        (FAURE, "Faure", 80.0, 79.2, FLIGHT_C),
        (GARCIA, "Garcia", 80.0, 79.2, FLIGHT_C),
        (HOFFMANN, "Hoffmann", 80.0, 78.0, FLIGHT_C),
        (IVANOV, "Ivanov", 80.0, 80.3, FLIGHT_C),
    ]
    .map(|(id, name, class_limit, bodyweight, flight)| Entry {
        id,
        name: name.to_owned(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(kg(class_limit)),
        date_of_birth: NaiveDate::from_ymd_opt(1995, 6, 15).unwrap(),
        division: "Open".to_owned(),
        guest: id == HOFFMANN,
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
            ranking_tie_breaks: vec![RankTieBreak::Bodyweight, RankTieBreak::FirstToReachTotal],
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
    let declared = |load, targets_record| {
        EventKind::Declared(Declaration {
            attempt,
            load,
            targets_record,
        })
    };
    let judged = |judgment| EventKind::Judged { attempt, judgment };
    let no_lift = Judgment::NoLift { reason: None };

    match (attempt.entry, attempt.lift, attempt.number.get()) {
        (EVANS, Lift::Pull, 2) => vec![
            declared(kg(75.5), false),
            EventKind::LoadCorrected { attempt, load },
            judged(judgment),
        ],
        (BAUER, Lift::Pull, 3) => vec![
            declared(load, true),
            judged(Judgment::GoodLift),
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
            judged(judgment),
        ],
        (ALVES, Lift::Dip, 3) => vec![declared(load, true), judged(judgment)],
        (BAUER, Lift::Dip, 3) => vec![declared(kg(105.0), true), judged(judgment)],
        (DUPONT, Lift::Dip, 3) => vec![
            declared(load, false),
            judged(judgment),
            EventKind::Appealed {
                attempt,
                granted: false,
            },
        ],
        (EVANS, Lift::Squat, 2) => vec![
            declared(load, false),
            judged(no_lift),
            EventKind::RetakeGranted {
                attempt,
                decision: Override::new("Martin", "Bar loaded with 165 kg").unwrap(),
            },
            judged(judgment),
        ],
        (ALVES, Lift::Squat, 3) => vec![
            declared(load, false),
            judged(no_lift),
            EventKind::Appealed {
                attempt,
                granted: true,
            },
        ],
        _ => vec![declared(load, false), judged(judgment)],
    }
}
