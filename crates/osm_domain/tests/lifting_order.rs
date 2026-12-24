mod common;

use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::rules;
use osm_domain::{
    AttemptId, AttemptTable, Declaration, Entry, EntryId, Event, EventId, EventKind, Flight,
    Judgment, Lift, Mass, OrderTieBreak, Override, Rules, Sex, WeightClass, current_attempt,
    lifting_order,
};

const A: EntryId = EntryId(1);
const B: EntryId = EntryId(2);
const FLIGHT: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 1,
    letter: 'A',
};
const GOOD: Judgment = Judgment::GoodLift;
const NO_LIFT: Judgment = Judgment::NoLift { reason: None };

const fn attempt(entry: EntryId, lift: Lift, number: u8) -> AttemptId {
    AttemptId {
        entry,
        lift,
        number: NonZeroU8::new(number).unwrap(),
    }
}

const fn dip(entry: EntryId, number: u8) -> AttemptId {
    attempt(entry, Lift::Dip, number)
}

fn declared(attempt: AttemptId, kg: f64) -> EventKind {
    EventKind::Declared(Declaration {
        attempt,
        load: Mass::from_kg(kg).unwrap(),
        targets_record: false,
    })
}

const fn judged(attempt: AttemptId, judgment: Judgment) -> EventKind {
    EventKind::Judged { attempt, judgment }
}

fn entry(id: EntryId, name: &str, bodyweight: f64) -> Entry {
    Entry {
        id,
        name: name.to_owned(),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        date_of_birth: NaiveDate::default(),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: Some(Mass::from_kg(bodyweight).unwrap()),
        flight: Some(FLIGHT),
    }
}

/// Returns the order of a lift between Alves (A, 70 kg) and Bauer (B, 75 kg).
fn order(lift: Lift, kinds: impl IntoIterator<Item = EventKind>) -> Vec<AttemptId> {
    order_with(&[], lift, kinds)
}

fn order_with(
    tie_breaks: &[OrderTieBreak],
    lift: Lift,
    kinds: impl IntoIterator<Item = EventKind>,
) -> Vec<AttemptId> {
    let entries = [entry(B, "Bauer", 75.0), entry(A, "Alves", 70.0)];
    order_entries(&entries, tie_breaks, lift, kinds)
}

fn order_entries(
    entries: &[Entry],
    tie_breaks: &[OrderTieBreak],
    lift: Lift,
    kinds: impl IntoIterator<Item = EventKind>,
) -> Vec<AttemptId> {
    let events: Vec<_> = (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect();
    let rules = Rules {
        lifting_order_tie_breaks: tie_breaks.to_vec(),
        ..rules([Lift::Dip, Lift::Squat])
    };
    let attempts = AttemptTable::from_events(entries, &rules, &events);
    lifting_order(entries, &attempts, &rules, FLIGHT, lift)
}

#[test]
fn orders_round_by_ascending_load() {
    let order = order(
        Lift::Dip,
        [declared(dip(A, 1), 40.0), declared(dip(B, 1), 30.0)],
    );
    assert_eq!(order, [dip(B, 1), dip(A, 1)]);
}

#[test]
fn finishes_round_before_starting_next() {
    let order = order(
        Lift::Dip,
        [
            declared(dip(A, 1), 40.0),
            declared(dip(B, 1), 50.0),
            judged(dip(A, 1), GOOD),
            declared(dip(A, 2), 45.0),
        ],
    );
    assert_eq!(order, [dip(B, 1), dip(A, 2)]);
}

#[test]
fn reorders_after_load_correction() {
    let order = order(
        Lift::Dip,
        [
            declared(dip(A, 1), 50.0),
            declared(dip(B, 1), 45.0),
            EventKind::LoadCorrected {
                attempt: dip(A, 1),
                load: Mass::from_grams(40_000),
            },
        ],
    );
    assert_eq!(order, [dip(A, 1), dip(B, 1)]);
}

#[test]
fn breaks_remaining_ties_by_name() {
    let order = order(
        Lift::Dip,
        [declared(dip(B, 1), 40.0), declared(dip(A, 1), 40.0)],
    );
    assert_eq!(order, [dip(A, 1), dip(B, 1)]);
}

#[test]
fn omits_athlete_who_skips_attempt() {
    let order = order(
        Lift::Dip,
        [
            declared(dip(A, 2), 40.0),
            judged(dip(A, 2), GOOD),
            declared(dip(B, 2), 45.0),
            judged(dip(B, 2), GOOD),
            declared(dip(B, 3), 50.0),
        ],
    );
    assert_eq!(order, [dip(B, 3)]);
}

#[test]
fn omits_undeclared_attempt() {
    let order = order(
        Lift::Dip,
        [declared(dip(A, 1), 40.0), judged(dip(A, 1), GOOD)],
    );
    assert_eq!(order, []);
}

#[test]
fn keeps_athlete_after_three_failed_dips() {
    let squat = attempt(A, Lift::Squat, 1);
    let failed_dips = (1..=3).flat_map(|number| {
        [
            declared(dip(A, number), 100.0),
            judged(dip(A, number), NO_LIFT),
        ]
    });
    let order = order(Lift::Squat, failed_dips.chain([declared(squat, 180.0)]));
    assert_eq!(order, [squat]);
}

#[test]
fn breaks_ties_by_bodyweight() {
    let order = order_entries(
        &[entry(A, "Zimmer", 70.0), entry(B, "Bauer", 75.0)],
        &[OrderTieBreak::Bodyweight],
        Lift::Dip,
        [declared(dip(A, 1), 40.0), declared(dip(B, 1), 40.0)],
    );
    assert_eq!(order, [dip(A, 1), dip(B, 1)]);
}

#[test]
fn missing_bodyweight_comes_last() {
    let unweighed = Entry {
        bodyweight: None,
        ..entry(A, "Alves", 70.0)
    };
    let order = order_entries(
        &[unweighed, entry(B, "Bauer", 75.0)],
        &[OrderTieBreak::Bodyweight],
        Lift::Dip,
        [declared(dip(A, 1), 40.0), declared(dip(B, 1), 40.0)],
    );
    assert_eq!(order, [dip(B, 1), dip(A, 1)]);
}

#[test]
fn breaks_ties_by_previous_order() {
    let order = order_with(
        &[OrderTieBreak::PreviousOrder, OrderTieBreak::Bodyweight],
        Lift::Dip,
        [
            declared(dip(A, 1), 40.0),
            declared(dip(B, 1), 40.0),
            judged(dip(B, 1), GOOD),
            judged(dip(A, 1), GOOD),
            declared(dip(A, 2), 45.0),
            declared(dip(B, 2), 45.0),
        ],
    );
    assert_eq!(order, [dip(B, 2), dip(A, 2)]);
}

#[test]
fn uses_pending_order_when_previous_round_is_unfinished() {
    let order = order_with(
        &[OrderTieBreak::PreviousOrder],
        Lift::Dip,
        [
            declared(dip(A, 1), 42.5),
            declared(dip(B, 1), 40.0),
            declared(dip(A, 2), 45.0),
            declared(dip(B, 2), 45.0),
        ],
    );
    assert_eq!(order, [dip(B, 1), dip(A, 1), dip(B, 2), dip(A, 2)]);
}

#[test]
fn places_skipped_previous_attempt_last() {
    let order = order_with(
        &[OrderTieBreak::PreviousOrder],
        Lift::Dip,
        [
            declared(dip(B, 1), 40.0),
            judged(dip(B, 1), GOOD),
            declared(dip(A, 2), 45.0),
            declared(dip(B, 2), 45.0),
        ],
    );
    assert_eq!(order, [dip(B, 2), dip(A, 2)]);
}

#[test]
fn ignores_weight_class_within_flight() {
    let c = EntryId(3);
    let lighter_class = Entry {
        weight_class: WeightClass::UpTo(Mass::from_grams(66_000)),
        ..entry(B, "Bauer", 65.0)
    };
    let order = order_entries(
        &[
            entry(A, "Alves", 72.0),
            lighter_class,
            entry(c, "Costa", 71.0),
        ],
        &[],
        Lift::Dip,
        [
            declared(dip(A, 1), 80.0),
            declared(dip(B, 1), 85.0),
            declared(dip(c, 1), 90.0),
        ],
    );
    assert_eq!(order, [dip(A, 1), dip(B, 1), dip(c, 1)]);
}

#[test]
fn keeps_order_when_another_lifter_is_selected() {
    let order = order(
        Lift::Dip,
        [declared(dip(A, 1), 40.0), declared(dip(B, 1), 45.0)],
    );
    assert_eq!(current_attempt(&order, None), Some(dip(A, 1)));
    assert_eq!(current_attempt(&order, Some(dip(B, 1))), Some(dip(B, 1)));
    assert_eq!(order, [dip(A, 1), dip(B, 1)]);
}

#[test]
fn selection_ends_once_judged() {
    let order = order(
        Lift::Dip,
        [
            declared(dip(A, 1), 40.0),
            declared(dip(B, 1), 45.0),
            judged(dip(B, 1), GOOD),
        ],
    );
    assert_eq!(current_attempt(&order, Some(dip(B, 1))), Some(dip(A, 1)));
}

#[test]
fn no_current_attempt_without_pending_attempts() {
    assert_eq!(current_attempt(&[], None), None);
}

#[test]
fn orders_retake_in_its_round() {
    const C: EntryId = EntryId(3);
    let entries = [
        entry(A, "Alves", 70.0),
        entry(B, "Bauer", 75.0),
        entry(C, "Costa", 72.0),
    ];
    let order = order_entries(
        &entries,
        &[],
        Lift::Dip,
        [
            declared(dip(A, 2), 45.0),
            declared(dip(B, 2), 50.0),
            declared(dip(C, 2), 42.5),
            judged(dip(A, 2), NO_LIFT),
            declared(dip(A, 3), 45.0),
            EventKind::RetakeGranted {
                attempt: dip(A, 2),
                decision: Override::new("Martin", "Bar loaded with 50 kg").unwrap(),
            },
        ],
    );
    assert_eq!(order, [dip(C, 2), dip(A, 2), dip(B, 2), dip(A, 3)]);
}
