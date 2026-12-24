mod common;

use std::collections::HashMap;
use std::num::NonZeroU8;

use common::rules;
use osm_domain::{
    AttemptId, AttemptTable, Declaration, EntryId, Event, EventId, EventKind, Format, Judgment,
    Lift, Mass, RuleViolation, Rules, validate_declaration,
};

#[test]
fn sorts_full_total_in_competition_order() {
    let format = Format::new([Lift::Squat, Lift::Dip, Lift::Pull, Lift::MuscleUp]).unwrap();
    assert_eq!(
        format.lifts(),
        [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat]
    );
}

#[test]
fn accepts_single_lift_format() {
    let format = Format::new([Lift::Pull]).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull]);
}

#[test]
fn sorts_partial_format_in_competition_order() {
    let format = Format::new([Lift::Dip, Lift::Pull]).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull, Lift::Dip]);
}

#[test]
fn rejects_format_without_lifts() {
    assert_eq!(Format::new([]), None);
}

#[test]
fn keeps_recorded_reason_when_rules_change() {
    let mut rules = Rules {
        no_lift_reasons: HashMap::from([(Lift::Dip, vec!["Depth".to_owned()])]),
        ..rules([Lift::Dip])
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
        AttemptTable::from_events(&[], &rules, &events)
            .get(attempt)
            .judgment,
        Some(Judgment::NoLift {
            reason: Some("Depth".to_owned())
        })
    );
}

fn declared(attempt: AttemptId, load: Mass) -> AttemptTable {
    AttemptTable::from_events(
        &[],
        &rules([Lift::Dip]),
        &[Event {
            id: EventId {
                platform: 1,
                seq: 1,
            },
            timestamp_ms: 0,
            kind: EventKind::Declared(Declaration {
                attempt,
                load,
                record_attempt: false,
            }),
        }],
    )
}

const fn attempt(lift: Lift, number: u8) -> AttemptId {
    AttemptId {
        entry: EntryId(1),
        lift,
        number: NonZeroU8::new(number).unwrap(),
    }
}

#[test]
fn checks_jump_against_rules_of_the_lift() {
    let rules = rules([Lift::Dip, Lift::Squat]);
    let second_attempt = |lift| {
        let attempts = declared(attempt(lift, 1), Mass::from_grams(100_000));
        let declaration = Declaration {
            attempt: attempt(lift, 2),
            load: Mass::from_grams(101_250),
            record_attempt: false,
        };
        validate_declaration(&[], &attempts, &rules, declaration)
    };

    assert_eq!(second_attempt(Lift::Dip), Ok(()));
    assert_eq!(
        second_attempt(Lift::Squat),
        Err(RuleViolation::JumpTooSmall {
            minimum: Mass::from_grams(2_500)
        })
    );
}

#[test]
fn checks_attempt_count_against_rules_of_the_meet() {
    let three_attempts = rules([Lift::Dip]);
    let two_attempts = Rules {
        attempts_per_lift: NonZeroU8::new(2).unwrap(),
        ..three_attempts.clone()
    };
    let third_dip = |rules| {
        let declaration = Declaration {
            attempt: attempt(Lift::Dip, 3),
            load: Mass::from_grams(40_000),
            record_attempt: false,
        };
        validate_declaration(&[], &AttemptTable::default(), rules, declaration)
    };

    assert_eq!(third_dip(&three_attempts), Ok(()));
    assert_eq!(
        third_dip(&two_attempts),
        Err(RuleViolation::TooManyAttempts {
            maximum: two_attempts.attempts_per_lift
        })
    );
}
