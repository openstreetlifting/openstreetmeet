use std::num::NonZeroU8;

use osm_domain::{
    AttemptId, Entry, EntryId, Event, EventId, EventKind, Format, Judgment, Lift, Mass, Sex,
    WeightClass,
};

pub const ALVES: EntryId = EntryId(1);
pub const BAUER: EntryId = EntryId(2);
pub const COSTA: EntryId = EntryId(3);
pub const DUPONT: EntryId = EntryId(4);
pub const EVANS: EntryId = EntryId(5);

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
    (Lift::Pull, BAUER, [60.0, 65.0, 70.0], 2),
    (Lift::Pull, COSTA, [45.0, 50.0, 52.5], 2),
    (Lift::Pull, DUPONT, [50.0, 55.0, 57.5], 2),
    (Lift::Pull, EVANS, [55.0, 57.5, 60.0], 2),
    (Lift::Dip, ALVES, [95.0, 100.0, 105.0], 2),
    (Lift::Dip, BAUER, [90.0, 95.0, 97.5], 2),
    (Lift::Dip, COSTA, [75.0, 80.0, 82.5], 2),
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
    pub format: Format,
    pub entries: Vec<Entry>,
    pub events: Vec<Event>,
}

pub fn reference_meet() -> ReferenceMeet {
    let entries = [
        (ALVES, "Alves"),
        (BAUER, "Bauer"),
        (COSTA, "Costa"),
        (DUPONT, "Dupont"),
        (EVANS, "Evans"),
    ]
    .map(|(id, name)| Entry {
        id,
        name: name.to_owned(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(kg(73.0)),
        division: "Open".to_owned(),
        bodyweight: None,
        flight: None,
    });

    let mut kinds = Vec::new();
    for (lift, entry, loads, good) in RESULTS {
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
            kinds.extend(attempt_events(attempt, kg(load), judgment));
        }
    }
    let events = (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect();

    ReferenceMeet {
        format: Format::new([Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat]).unwrap(),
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
            EventKind::Declared {
                attempt,
                load: kg(75.5),
            },
            EventKind::LoadCorrected { attempt, load },
            EventKind::Judged { attempt, judgment },
        ],
        (BAUER, Lift::Pull, 3) => vec![
            EventKind::Declared { attempt, load },
            EventKind::Judged {
                attempt,
                judgment: Judgment::GoodLift,
            },
            EventKind::JudgmentCorrected { attempt, judgment },
        ],
        _ => vec![
            EventKind::Declared { attempt, load },
            EventKind::Judged { attempt, judgment },
        ],
    }
}
