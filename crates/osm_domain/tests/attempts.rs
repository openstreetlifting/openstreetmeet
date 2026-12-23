mod common;

use std::num::NonZeroU8;

use common::rules;
use osm_domain::{
    Attempt, AttemptId, AttemptTable, Declaration, EntryId, Event, EventId, EventKind, Judgment,
    Lift, Mass, RuleViolation, Rules, validate_declaration,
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
        EventKind::Declared(Declaration {
            attempt: dip,
            load,
            record_attempt: false,
        }),
        EventKind::Judged {
            attempt: dip,
            judgment: Judgment::GoodLift,
        },
        EventKind::JudgmentCorrected {
            attempt: dip,
            judgment: Judgment::NoLift { reason: None },
        },
    ]);

    assert_eq!(
        AttemptTable::from_events(&events).get(dip),
        Attempt {
            load: Some(load),
            judgment: Some(Judgment::NoLift { reason: None }),
            judged_at: Some(EventId {
                platform: 1,
                seq: 2,
            }),
        }
    );
}

#[test]
fn undeclared_attempt() {
    let events = log([EventKind::Declared(Declaration {
        attempt: attempt(Lift::Pull, 1),
        load: Mass::from_grams(50_000),
        record_attempt: false,
    })]);

    let second_pull = AttemptTable::from_events(&events).get(attempt(Lift::Pull, 2));
    assert_eq!(second_pull.load, None);
}

#[test]
fn mistyped_load() {
    let squat = attempt(Lift::Squat, 3);
    let events = log([
        EventKind::Declared(Declaration {
            attempt: squat,
            load: Mass::from_grams(190_000),
            record_attempt: false,
        }),
        EventKind::LoadCorrected {
            attempt: squat,
            load: Mass::from_grams(180_000),
        },
    ]);

    let squat = AttemptTable::from_events(&events).get(squat);
    assert_eq!(squat.load, Some(Mass::from_grams(180_000)));
}

#[test]
fn no_lift_with_reason() {
    let dip = attempt(Lift::Dip, 1);
    let no_lift = Judgment::NoLift {
        reason: Some("Shoulder depth".to_owned()),
    };
    let events = log([EventKind::Judged {
        attempt: dip,
        judgment: no_lift.clone(),
    }]);

    let dip = AttemptTable::from_events(&events).get(dip);
    assert_eq!(dip.judgment, Some(no_lift));
}

/// Checks a dip declared after the given earlier dips.
fn declare_dip(
    rules: &Rules,
    earlier: &[(u8, i32)],
    number: u8,
    grams: i32,
) -> Result<(), RuleViolation> {
    let events = log(earlier.iter().map(|&(number, grams)| {
        EventKind::Declared(Declaration {
            attempt: attempt(Lift::Dip, number),
            load: Mass::from_grams(grams),
            record_attempt: false,
        })
    }));
    let attempts = AttemptTable::from_events(&events);
    let load = Mass::from_grams(grams);
    let declaration = Declaration {
        attempt: attempt(Lift::Dip, number),
        load,
        record_attempt: false,
    };
    validate_declaration(rules, &attempts, declaration)
}

#[test]
fn jump_too_small() {
    let violation = declare_dip(&rules([Lift::Dip]), &[(1, 40_000)], 2, 40_500).unwrap_err();
    assert_eq!(
        violation,
        RuleViolation::JumpTooSmall {
            minimum: Mass::from_grams(1_250)
        }
    );
    assert_eq!(violation.to_string(), "the minimum jump is 1.25 kg");
}

#[test]
fn load_going_down() {
    let mut rules = rules([Lift::Dip]);
    assert_eq!(
        declare_dip(&rules, &[(1, 40_000)], 2, 37_500),
        Err(RuleViolation::LoadDecrease {
            previous: Mass::from_grams(40_000)
        })
    );

    rules.decrease_allowed = true;
    assert_eq!(declare_dip(&rules, &[(1, 40_000)], 2, 37_500), Ok(()));
}

#[test]
fn same_load_again() {
    let result = declare_dip(&rules([Lift::Dip]), &[(1, 40_000)], 2, 40_000);
    assert_eq!(result, Ok(()));
}

#[test]
fn opener_too_light() {
    let mut rules = rules([Lift::Dip]);
    rules.lifts.dip.minimum_opener = Mass::from_grams(1_250);
    assert_eq!(
        declare_dip(&rules, &[], 1, 0),
        Err(RuleViolation::BelowMinimumOpener {
            minimum: Mass::from_grams(1_250)
        })
    );
    assert_eq!(declare_dip(&rules, &[], 1, 1_250), Ok(()));
}

#[test]
fn jump_after_a_skipped_attempt() {
    assert_eq!(
        declare_dip(&rules([Lift::Dip]), &[(1, 40_000)], 3, 40_500),
        Err(RuleViolation::JumpTooSmall {
            minimum: Mass::from_grams(1_250)
        })
    );
}

#[test]
fn record_micro_jump() {
    let rules = rules([Lift::Pull]);
    let attempts = AttemptTable::from_events(&log([EventKind::Declared(Declaration {
        attempt: attempt(Lift::Pull, 2),
        load: Mass::from_grams(50_000),
        record_attempt: false,
    })]));
    let third_pull = |grams, record_attempt| {
        let declaration = Declaration {
            attempt: attempt(Lift::Pull, 3),
            load: Mass::from_grams(grams),
            record_attempt,
        };
        validate_declaration(&rules, &attempts, declaration)
    };
    let too_small = Err(RuleViolation::JumpTooSmall {
        minimum: Mass::from_grams(1_250),
    });

    assert_eq!(third_pull(50_500, true), Ok(()));
    assert_eq!(third_pull(50_500, false), too_small);
    assert_eq!(third_pull(50_600, true), too_small);
    assert_eq!(third_pull(55_000, true), Ok(()));
}

#[test]
fn attempt_already_judged() {
    let rules = rules([Lift::Dip]);
    let declaration = Declaration {
        attempt: attempt(Lift::Dip, 1),
        load: Mass::from_grams(40_000),
        record_attempt: false,
    };
    let events = log([
        EventKind::Declared(declaration),
        EventKind::Judged {
            attempt: declaration.attempt,
            judgment: Judgment::GoodLift,
        },
    ]);
    let heavier = Declaration {
        load: Mass::from_grams(45_000),
        ..declaration
    };

    let pending = AttemptTable::from_events(&events[..1]);
    assert_eq!(validate_declaration(&rules, &pending, heavier), Ok(()));
    let judged = AttemptTable::from_events(&events);
    assert_eq!(
        validate_declaration(&rules, &judged, heavier),
        Err(RuleViolation::AlreadyJudged)
    );
}
