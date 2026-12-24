mod common;

use std::collections::HashMap;
use std::num::NonZeroU8;

use common::rules;
use osm_domain::{
    Attempt, AttemptId, AttemptTable, Declaration, Entry, EntryId, Event, EventId, EventKind,
    Flight, Judgment, Lift, Mass, Override, OverrideError, RuleViolation, Rules, Sex, WeightClass,
    proposed_load, validate_declaration,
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
fn applies_judgment_correction() {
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
            declarations: 1,
            judgment: Some(Judgment::NoLift { reason: None }),
            judged_at: Some(EventId {
                platform: 1,
                seq: 2,
            }),
        }
    );
}

#[test]
fn leaves_undeclared_attempt_without_load() {
    let events = log([EventKind::Declared(Declaration {
        attempt: attempt(Lift::Pull, 1),
        load: Mass::from_grams(50_000),
        record_attempt: false,
    })]);

    let second_pull = AttemptTable::from_events(&events).get(attempt(Lift::Pull, 2));
    assert_eq!(second_pull.load, None);
}

#[test]
fn applies_load_correction() {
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
fn keeps_no_lift_reason() {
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
    validate_declaration(&[], &attempts, rules, declaration)
}

#[test]
fn rejects_jump_below_minimum() {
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
fn rejects_load_decrease_unless_allowed() {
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
fn accepts_repeated_load() {
    let result = declare_dip(&rules([Lift::Dip]), &[(1, 40_000)], 2, 40_000);
    assert_eq!(result, Ok(()));
}

#[test]
fn rejects_load_below_minimum_opener() {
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
fn compares_jump_with_last_declared_attempt() {
    assert_eq!(
        declare_dip(&rules([Lift::Dip]), &[(1, 40_000)], 3, 40_500),
        Err(RuleViolation::JumpTooSmall {
            minimum: Mass::from_grams(1_250)
        })
    );
}

#[test]
fn accepts_micro_jumps_only_for_record_attempts() {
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
        validate_declaration(&[], &attempts, &rules, declaration)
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
fn rejects_declaration_when_attempt_is_judged() {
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
    assert_eq!(validate_declaration(&[], &pending, &rules, heavier), Ok(()));
    let judged = AttemptTable::from_events(&events);
    assert_eq!(
        validate_declaration(&[], &judged, &rules, heavier),
        Err(RuleViolation::AlreadyJudged)
    );
}

/// Declares a third squat after another athlete lifted 180 kg in that round.
fn change_third_squat(rules: &Rules, other_flight: char, grams: i32) -> Result<(), RuleViolation> {
    let entry = |id, letter| Entry {
        id: EntryId(id),
        name: format!("Athlete {id}"),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        division: "Open".to_owned(),
        bodyweight: None,
        flight: Some(Flight {
            day: NonZeroU8::MIN,
            platform: 1,
            letter,
        }),
    };
    let squat = attempt(Lift::Squat, 3);
    let lifted = AttemptId {
        entry: EntryId(2),
        ..squat
    };
    let declaration = |attempt, grams| Declaration {
        attempt,
        load: Mass::from_grams(grams),
        record_attempt: false,
    };
    let attempts = AttemptTable::from_events(&log([
        EventKind::Declared(declaration(squat, 185_000)),
        EventKind::Declared(declaration(lifted, 180_000)),
        EventKind::Judged {
            attempt: lifted,
            judgment: Judgment::NoLift { reason: None },
        },
    ]));
    validate_declaration(
        &[entry(1, 'A'), entry(2, other_flight)],
        &attempts,
        rules,
        declaration(squat, grams),
    )
}

#[test]
fn rejects_load_below_round_unless_allowed() {
    let mut rules = rules([Lift::Squat]);
    assert_eq!(
        change_third_squat(&rules, 'A', 175_000),
        Err(RuleViolation::RoundDecrease {
            heaviest: Mass::from_grams(180_000)
        })
    );
    assert_eq!(change_third_squat(&rules, 'A', 180_000), Ok(()));

    rules.round_decrease_allowed = true;
    assert_eq!(change_third_squat(&rules, 'A', 175_000), Ok(()));
}

#[test]
fn ignores_rounds_of_other_flights() {
    let rules = rules([Lift::Squat]);
    assert_eq!(change_third_squat(&rules, 'B', 175_000), Ok(()));
}

/// Changes a third squat, limited to two changes, after the given events.
fn change_limited_squat(kinds: impl IntoIterator<Item = EventKind>) -> Result<(), RuleViolation> {
    let mut rules = rules([Lift::Squat]);
    rules.lifts.squat.change_limits = HashMap::from([(NonZeroU8::new(3).unwrap(), 2)]);
    let attempts = AttemptTable::from_events(&log(kinds));
    validate_declaration(&[], &attempts, &rules, third_squat(200_000))
}

const fn third_squat(grams: i32) -> Declaration {
    Declaration {
        attempt: attempt(Lift::Squat, 3),
        load: Mass::from_grams(grams),
        record_attempt: false,
    }
}

#[test]
fn rejects_changes_beyond_limit() {
    let declared = [180_000, 185_000, 190_000].map(|grams| EventKind::Declared(third_squat(grams)));
    assert_eq!(
        change_limited_squat(declared),
        Err(RuleViolation::TooManyChanges { maximum: 2 })
    );
}

#[test]
fn first_declaration_is_not_a_change() {
    let first = EventKind::Declared(third_squat(180_000));
    let first_change = EventKind::Declared(third_squat(185_000));

    assert_eq!(change_limited_squat([]), Ok(()));
    assert_eq!(change_limited_squat([first.clone()]), Ok(()));
    assert_eq!(change_limited_squat([first, first_change]), Ok(()));
}

#[test]
fn load_correction_is_not_a_change() {
    let result = change_limited_squat([
        EventKind::Declared(third_squat(180_000)),
        EventKind::Declared(third_squat(195_000)),
        EventKind::LoadCorrected {
            attempt: attempt(Lift::Squat, 3),
            load: Mass::from_grams(185_000),
        },
    ]);
    assert_eq!(result, Ok(()));
}

#[test]
fn records_forced_declaration() {
    let rules = rules([Lift::Dip]);
    let dip = |number, grams| Declaration {
        attempt: attempt(Lift::Dip, number),
        load: Mass::from_grams(grams),
        record_attempt: false,
    };
    let first = EventKind::Declared(dip(1, 40_000));
    let second = dip(2, 40_500);
    let attempts = AttemptTable::from_events(&log([first.clone()]));
    let violation = validate_declaration(&[], &attempts, &rules, second).unwrap_err();
    assert!(violation.can_be_forced());

    let decision = Override::new("Dupont", "Wrong load announced").unwrap();
    assert_eq!(decision.official(), "Dupont");
    assert_eq!(decision.reason(), "Wrong load announced");
    let events = log([
        first,
        EventKind::DeclarationForced {
            declaration: second,
            decision,
        },
    ]);
    let second_dip = AttemptTable::from_events(&events).get(second.attempt);
    assert_eq!(second_dip.load, Some(second.load));
    assert_eq!(second_dip.declarations, 1);
}

#[test]
fn rejects_override_without_official() {
    for name in ["", "  "] {
        assert_eq!(
            Override::new(name, "Wrong load announced"),
            Err(OverrideError::MissingOfficial)
        );
    }
}

#[test]
fn rejects_override_without_reason() {
    assert_eq!(
        Override::new("Dupont", " "),
        Err(OverrideError::MissingReason)
    );
}

#[test]
fn forbids_forcing_judged_or_extra_attempts() {
    assert!(!RuleViolation::AlreadyJudged.can_be_forced());
    let maximum = NonZeroU8::new(3).unwrap();
    assert!(!RuleViolation::TooManyAttempts { maximum }.can_be_forced());
}

/// Returns the load suggested for a dip after the given dips.
fn proposed_dip(earlier: &[(u8, i32, Option<Judgment>)], number: u8) -> Option<Mass> {
    let kinds = earlier.iter().flat_map(|(number, grams, judgment)| {
        let attempt = attempt(Lift::Dip, *number);
        let declared = EventKind::Declared(Declaration {
            attempt,
            load: Mass::from_grams(*grams),
            record_attempt: false,
        });
        let judged = judgment
            .clone()
            .map(|judgment| EventKind::Judged { attempt, judgment });
        [Some(declared), judged].into_iter().flatten()
    });
    let attempts = AttemptTable::from_events(&log(kinds));
    proposed_load(&attempts, &rules([Lift::Dip]), attempt(Lift::Dip, number))
}

const GOOD: Option<Judgment> = Some(Judgment::GoodLift);
const NO_LIFT: Option<Judgment> = Some(Judgment::NoLift { reason: None });

#[test]
fn proposes_same_load_after_no_lift() {
    let proposed = proposed_dip(&[(1, 30_000, NO_LIFT)], 2);
    assert_eq!(proposed, Some(Mass::from_grams(30_000)));
}

#[test]
fn proposes_minimum_jump_after_good_lift() {
    let proposed = proposed_dip(&[(1, 30_000, GOOD)], 2);
    assert_eq!(proposed, Some(Mass::from_grams(31_250)));
}

#[test]
fn proposes_from_last_declared_attempt() {
    let proposed = proposed_dip(&[(1, 30_000, GOOD)], 3);
    assert_eq!(proposed, Some(Mass::from_grams(31_250)));
}

#[test]
fn proposes_nothing_when_not_applicable() {
    assert_eq!(proposed_dip(&[], 1), None);
    assert_eq!(proposed_dip(&[(1, 30_000, None)], 2), None);
    assert_eq!(
        proposed_dip(&[(1, 30_000, GOOD), (2, 35_000, None)], 2),
        None
    );
    assert_eq!(proposed_dip(&[(3, 30_000, GOOD)], 4), None);
}
