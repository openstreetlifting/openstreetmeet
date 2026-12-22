use std::num::NonZeroU8;

use osm_domain::{
    AttemptId, AttemptTable, EntryId, Event, EventId, EventKind, Format, Judgment, Lift, Mass,
};

const ATHLETE: EntryId = EntryId(1);
const GOOD: Judgment = Judgment::GoodLift;
const NO_LIFT: Judgment = Judgment::NoLift { reason: None };

fn table(attempts: impl IntoIterator<Item = (Lift, u8, i32, Judgment)>) -> AttemptTable {
    let kinds = attempts
        .into_iter()
        .flat_map(|(lift, number, grams, judgment)| {
            let attempt = AttemptId {
                entry: ATHLETE,
                lift,
                number: NonZeroU8::new(number).unwrap(),
            };
            let load = Mass::from_grams(grams);
            [
                EventKind::Declared { attempt, load },
                EventKind::Judged { attempt, judgment },
            ]
        });
    let events: Vec<_> = (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect();
    AttemptTable::from_events(&events)
}

fn full_total() -> Format {
    Format::new([Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat]).unwrap()
}

#[test]
fn total() {
    let table = table([
        (Lift::MuscleUp, 1, 20_000, GOOD),
        (Lift::Pull, 1, 55_000, GOOD),
        (Lift::Pull, 2, 60_000, GOOD),
        (Lift::Pull, 3, 65_000, NO_LIFT),
        (Lift::Dip, 1, 100_000, GOOD),
        (Lift::Squat, 1, 180_000, GOOD),
    ]);

    let best_pull = table.best_lift(ATHLETE, Lift::Pull);
    assert_eq!(best_pull, Some(Mass::from_grams(60_000)));
    let total = table.total(ATHLETE, &full_total());
    assert_eq!(total, Some(Mass::from_grams(360_000)));
}

#[test]
fn bodyweight_muscle_up() {
    let table = table([
        (Lift::MuscleUp, 1, 0, GOOD),
        (Lift::Pull, 1, 60_000, GOOD),
        (Lift::Dip, 1, 100_000, GOOD),
        (Lift::Squat, 1, 180_000, GOOD),
    ]);

    let best_muscle_up = table.best_lift(ATHLETE, Lift::MuscleUp);
    assert_eq!(best_muscle_up, Some(Mass::from_grams(0)));
    let total = table.total(ATHLETE, &full_total());
    assert_eq!(total, Some(Mass::from_grams(340_000)));
}

#[test]
fn three_failed_dips() {
    let table = table([
        (Lift::MuscleUp, 1, 20_000, GOOD),
        (Lift::Pull, 1, 60_000, GOOD),
        (Lift::Dip, 1, 100_000, NO_LIFT),
        (Lift::Dip, 2, 100_000, NO_LIFT),
        (Lift::Dip, 3, 100_000, NO_LIFT),
        (Lift::Squat, 1, 180_000, GOOD),
    ]);

    assert_eq!(table.best_lift(ATHLETE, Lift::Dip), None);
    assert_eq!(table.total(ATHLETE, &full_total()), None);
}

#[test]
fn single_lift_meet_total() {
    let table = table([(Lift::Pull, 1, 50_000, GOOD), (Lift::Pull, 2, 60_000, GOOD)]);

    let format = Format::new([Lift::Pull]).unwrap();
    let total = table.total(ATHLETE, &format);
    assert_eq!(total, Some(Mass::from_grams(60_000)));
}

#[test]
fn pull_and_dip_meet_total() {
    let table = table([(Lift::Pull, 1, 60_000, GOOD), (Lift::Dip, 1, 100_000, GOOD)]);

    let format = Format::new([Lift::Pull, Lift::Dip]).unwrap();
    let total = table.total(ATHLETE, &format);
    assert_eq!(total, Some(Mass::from_grams(160_000)));
}
