mod common;

use std::collections::HashMap;
use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::rules;
use osm_domain::{
    AppealError, Attempt, AttemptId, AttemptTable, Declaration, Entry, EntryId, Event, EventId,
    EventKind, Flight, Judgment, Lift, Mass, Override, OverrideError, RuleViolation, Rules, Sex,
    WeightClass, proposed_load, validate_appeal, validate_declaration,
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

fn table(events: &[Event]) -> AttemptTable {
    AttemptTable::from_events(&[], &rules([Lift::Dip]), events)
}

#[test]
fn applies_judgment_correction() {
    let dip = attempt(Lift::Dip, 1);
    let load = Mass::from_grams(40_000);
    let events = log([
        EventKind::Declared(Declaration {
            attempt: dip,
            load,
            targets_record: false,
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
        table(&events).get(dip),
        Attempt {
            load: Some(load),
            targets_record: false,
            declarations: 1,
            judgment: Some(Judgment::NoLift { reason: None }),
            judged_at: Some(EventId {
                platform: 1,
                seq: 2,
            }),
            rejected_appeals: 0,
            needs_review: false,
        }
    );
}

#[test]
fn leaves_undeclared_attempt_without_load() {
    let events = log([EventKind::Declared(Declaration {
        attempt: attempt(Lift::Pull, 1),
        load: Mass::from_grams(50_000),
        targets_record: false,
    })]);

    let second_pull = table(&events).get(attempt(Lift::Pull, 2));
    assert_eq!(second_pull.load, None);
}

#[test]
fn applies_load_correction() {
    let squat = attempt(Lift::Squat, 3);
    let events = log([
        EventKind::Declared(Declaration {
            attempt: squat,
            load: Mass::from_grams(190_000),
            targets_record: false,
        }),
        EventKind::LoadCorrected {
            attempt: squat,
            load: Mass::from_grams(180_000),
        },
    ]);

    let squat = table(&events).get(squat);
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

    let dip = table(&events).get(dip);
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
            targets_record: false,
        })
    }));
    let attempts = table(&events);
    let load = Mass::from_grams(grams);
    let declaration = Declaration {
        attempt: attempt(Lift::Dip, number),
        load,
        targets_record: false,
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
    let attempts = table(&log([EventKind::Declared(Declaration {
        attempt: attempt(Lift::Pull, 2),
        load: Mass::from_grams(50_000),
        targets_record: false,
    })]));
    let third_pull = |grams, targets_record| {
        let declaration = Declaration {
            attempt: attempt(Lift::Pull, 3),
            load: Mass::from_grams(grams),
            targets_record,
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
        targets_record: false,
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

    let pending = table(&events[..1]);
    assert_eq!(validate_declaration(&[], &pending, &rules, heavier), Ok(()));
    let judged = table(&events);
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
        date_of_birth: NaiveDate::default(),
        division: "Open".to_owned(),
        guest: false,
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
        targets_record: false,
    };
    let attempts = table(&log([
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
    let attempts = table(&log(kinds));
    validate_declaration(&[], &attempts, &rules, third_squat(200_000))
}

const fn third_squat(grams: i32) -> Declaration {
    Declaration {
        attempt: attempt(Lift::Squat, 3),
        load: Mass::from_grams(grams),
        targets_record: false,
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
        targets_record: false,
    };
    let first = EventKind::Declared(dip(1, 40_000));
    let second = dip(2, 40_500);
    let attempts = table(&log([first.clone()]));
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
    let second_dip = table(&events).get(second.attempt);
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
            targets_record: false,
        });
        let judged = judgment
            .clone()
            .map(|judgment| EventKind::Judged { attempt, judgment });
        [Some(declared), judged].into_iter().flatten()
    });
    let attempts = table(&log(kinds));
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

#[test]
fn replays_events_in_id_order() {
    let dip = attempt(Lift::Dip, 1);
    let mut events = log([
        EventKind::Judged {
            attempt: dip,
            judgment: Judgment::GoodLift,
        },
        EventKind::JudgmentCorrected {
            attempt: dip,
            judgment: Judgment::NoLift { reason: None },
        },
    ]);
    events.reverse();
    events[0].timestamp_ms = 0;

    assert_eq!(table(&events).get(dip).judgment, NO_LIFT);
}

fn contender(id: u32) -> Entry {
    Entry {
        id: EntryId(id),
        name: format!("Athlete {id}"),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        date_of_birth: NaiveDate::default(),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: None,
        flight: Some(Flight {
            day: NonZeroU8::MIN,
            platform: 1,
            letter: 'A',
        }),
    }
}

const fn third_pull(id: u32) -> AttemptId {
    AttemptId {
        entry: EntryId(id),
        ..attempt(Lift::Pull, 3)
    }
}

const fn record_pull(id: u32) -> EventKind {
    EventKind::Declared(Declaration {
        attempt: third_pull(id),
        load: Mass::from_grams(60_000),
        targets_record: true,
    })
}

const fn good_pull(id: u32) -> EventKind {
    EventKind::Judged {
        attempt: third_pull(id),
        judgment: Judgment::GoodLift,
    }
}

const fn corrected_to_no_lift(id: u32) -> EventKind {
    EventKind::JudgmentCorrected {
        attempt: third_pull(id),
        judgment: Judgment::NoLift { reason: None },
    }
}

/// Returns the third pull of an athlete, in grams.
fn pull_load(entries: &[Entry], kinds: impl IntoIterator<Item = EventKind>, id: u32) -> i32 {
    let attempts = AttemptTable::from_events(entries, &rules([Lift::Pull]), &log(kinds));
    attempts.get(third_pull(id)).load.unwrap().grams()
}

#[test]
fn raises_identical_record_attempt() {
    let entries = [contender(1), contender(2)];
    let declared = [record_pull(1), record_pull(2)];
    assert_eq!(pull_load(&entries, declared.clone(), 2), 60_000);

    let lifted = declared.into_iter().chain([good_pull(1)]);
    assert_eq!(pull_load(&entries, lifted.clone(), 2), 61_250);
    assert_eq!(pull_load(&entries, lifted, 1), 60_000);
}

#[test]
fn raises_past_every_identical_record() {
    let entries = [contender(1), contender(2), contender(3)];
    let kinds = [
        record_pull(1),
        record_pull(2),
        record_pull(3),
        good_pull(1),
        good_pull(2),
    ];
    assert_eq!(pull_load(&entries, kinds.clone(), 2), 61_250);
    assert_eq!(pull_load(&entries, kinds, 3), 62_500);
}

#[test]
fn restores_declared_load_when_record_is_corrected() {
    let entries = [contender(1), contender(2)];
    let kinds = [
        record_pull(1),
        record_pull(2),
        good_pull(1),
        corrected_to_no_lift(1),
    ];
    assert_eq!(pull_load(&entries, kinds, 2), 60_000);
}

#[test]
fn keeps_raised_load_once_lifted() {
    let entries = [contender(1), contender(2)];
    let kinds = [
        record_pull(1),
        record_pull(2),
        good_pull(1),
        good_pull(2),
        corrected_to_no_lift(1),
    ];
    assert_eq!(pull_load(&entries, kinds, 2), 61_250);
}

#[test]
fn ignores_records_of_other_categories_and_platforms() {
    let other = contender(2);
    let other_platform = other.flight.map(|flight| Flight {
        platform: 2,
        ..flight
    });
    for other in [
        Entry {
            sex: Sex::F,
            ..other.clone()
        },
        Entry {
            weight_class: WeightClass::UpTo(Mass::from_grams(80_000)),
            ..other.clone()
        },
        Entry {
            division: "Master".to_owned(),
            ..other.clone()
        },
        Entry {
            flight: other_platform,
            ..other
        },
    ] {
        let kinds = [record_pull(1), record_pull(2), good_pull(1)];
        let entries = [contender(1), other];
        assert_eq!(pull_load(&entries, kinds, 2), 60_000, "{:?}", entries[1]);
    }
}

fn dips_with_retake() -> [EventKind; 5] {
    let dip = attempt(Lift::Dip, 2);
    [
        EventKind::Declared(Declaration {
            attempt: attempt(Lift::Dip, 1),
            load: Mass::from_grams(40_000),
            targets_record: false,
        }),
        EventKind::Judged {
            attempt: attempt(Lift::Dip, 1),
            judgment: Judgment::GoodLift,
        },
        EventKind::Declared(Declaration {
            attempt: dip,
            load: Mass::from_grams(45_000),
            targets_record: false,
        }),
        EventKind::Judged {
            attempt: dip,
            judgment: Judgment::NoLift { reason: None },
        },
        EventKind::RetakeGranted {
            attempt: dip,
            decision: Override::new("Martin", "Bar loaded with 50 kg").unwrap(),
        },
    ]
}

#[test]
fn keeps_load_and_changes_after_granting_retake() {
    let retaken = table(&log(dips_with_retake())).get(attempt(Lift::Dip, 2));
    assert_eq!(
        retaken,
        Attempt {
            load: Some(Mass::from_grams(45_000)),
            targets_record: false,
            declarations: 1,
            judgment: None,
            judged_at: None,
            rejected_appeals: 0,
            needs_review: false,
        }
    );
}

#[test]
fn replaces_result_with_retake() {
    let dip = attempt(Lift::Dip, 2);
    let best_dip = |events: &[Event]| table(events).best_lift(EntryId(1), Lift::Dip);
    let events = log(dips_with_retake());
    assert_eq!(best_dip(&events), Some(Mass::from_grams(40_000)));

    let judged = EventKind::Judged {
        attempt: dip,
        judgment: Judgment::GoodLift,
    };
    let events = log(dips_with_retake().into_iter().chain([judged]));
    assert_eq!(table(&events).get(dip).judgment, Some(Judgment::GoodLift));
    assert_eq!(best_dip(&events), Some(Mass::from_grams(45_000)));
}

const fn judged_dip(number: u8, judgment: Judgment) -> EventKind {
    EventKind::Judged {
        attempt: attempt(Lift::Dip, number),
        judgment,
    }
}

const fn appealed_dip(number: u8, granted: bool) -> EventKind {
    EventKind::Appealed {
        attempt: attempt(Lift::Dip, number),
        granted,
    }
}

const REFUSED: Judgment = Judgment::NoLift { reason: None };

#[test]
fn gives_appeal_back_when_granted() {
    let attempts = table(&log([judged_dip(1, REFUSED), appealed_dip(1, true)]));

    let dip = attempts.get(attempt(Lift::Dip, 1));
    assert_eq!(dip.judgment, Some(Judgment::GoodLift));
    assert_eq!(attempts.appeals_left(EntryId(1), &rules([Lift::Dip])), 1);
}

#[test]
fn uses_up_lost_appeal() {
    let no_lift = Judgment::NoLift {
        reason: Some("Lockout".to_owned()),
    };
    let attempts = table(&log([
        judged_dip(1, no_lift.clone()),
        appealed_dip(1, false),
    ]));
    let rules = rules([Lift::Dip]);

    let dip = attempts.get(attempt(Lift::Dip, 1));
    assert_eq!(dip.judgment, Some(no_lift));
    assert_eq!(attempts.appeals_left(EntryId(1), &rules), 0);
    assert_eq!(attempts.appeals_left(EntryId(2), &rules), 1);
}

#[test]
fn rejects_appeal_without_appeal_left() {
    let attempts = table(&log([
        judged_dip(1, REFUSED),
        appealed_dip(1, false),
        judged_dip(2, REFUSED),
    ]));
    let mut rules = rules([Lift::Dip]);
    let second_dip = attempt(Lift::Dip, 2);

    assert_eq!(
        validate_appeal(&attempts, &rules, second_dip),
        Err(AppealError::NoAppealLeft)
    );
    rules.appeals_per_athlete = 2;
    assert_eq!(validate_appeal(&attempts, &rules, second_dip), Ok(()));
}

#[test]
fn accepts_appeal_only_against_no_lift() {
    let attempts = table(&log([
        judged_dip(1, REFUSED),
        judged_dip(2, Judgment::GoodLift),
    ]));
    let appeal =
        |number| validate_appeal(&attempts, &rules([Lift::Dip]), attempt(Lift::Dip, number));

    assert_eq!(appeal(1), Ok(()));
    assert_eq!(appeal(2), Err(AppealError::NothingToAppeal));
    assert_eq!(appeal(3), Err(AppealError::NothingToAppeal));
}

const fn declared_dip(number: u8, grams: i32) -> EventKind {
    EventKind::Declared(Declaration {
        attempt: attempt(Lift::Dip, number),
        load: Mass::from_grams(grams),
        targets_record: false,
    })
}

fn overridden_dip(number: u8, judgment: Judgment) -> EventKind {
    EventKind::JudgmentOverridden {
        attempt: attempt(Lift::Dip, number),
        judgment,
        decision: Override::new("Martin", "Shoulders clearly below the elbows").unwrap(),
    }
}

#[test]
fn applies_jury_override_without_using_appeal() {
    for (judged, overridden) in [(REFUSED, Judgment::GoodLift), (Judgment::GoodLift, REFUSED)] {
        let attempts = table(&log([
            judged_dip(1, judged),
            overridden_dip(1, overridden.clone()),
        ]));

        let dip = attempts.get(attempt(Lift::Dip, 1));
        assert_eq!(dip.judgment, Some(overridden));
        assert_eq!(attempts.appeals_left(EntryId(1), &rules([Lift::Dip])), 1);
    }
}

/// Returns the second dip, declared before `kinds` and after a failed first dip.
fn second_dip_after(kinds: impl IntoIterator<Item = EventKind>) -> Attempt {
    let declared = [
        declared_dip(1, 40_000),
        judged_dip(1, REFUSED),
        declared_dip(2, 40_000),
    ];
    table(&log(declared.into_iter().chain(kinds))).get(attempt(Lift::Dip, 2))
}

#[test]
fn flags_next_declaration_after_reversal() {
    for reversal in [appealed_dip(1, true), overridden_dip(1, Judgment::GoodLift)] {
        let second_dip = second_dip_after([reversal]);
        assert!(second_dip.needs_review);
        assert_eq!(second_dip.load, Some(Mass::from_grams(40_000)));
    }
}

#[test]
fn keeps_next_declaration_unflagged_without_reversal() {
    let other_reason = Judgment::NoLift {
        reason: Some("Lockout".to_owned()),
    };
    for ruling in [appealed_dip(1, false), overridden_dip(1, other_reason)] {
        assert!(!second_dip_after([ruling]).needs_review);
    }
}

#[test]
fn clears_flag_once_redeclared_or_judged() {
    for next in [declared_dip(2, 41_250), judged_dip(2, Judgment::GoodLift)] {
        let second_dip = second_dip_after([appealed_dip(1, true), next]);
        assert!(!second_dip.needs_review);
    }
}

#[test]
fn flags_only_pending_declaration() {
    let second_dip = second_dip_after([judged_dip(2, REFUSED), appealed_dip(1, true)]);
    assert!(!second_dip.needs_review);
}

fn minimum_pull_jump_changed(grams: i32) -> EventKind {
    let mut rules = rules([Lift::Pull]);
    rules.lifts.pull.minimum_jump = Mass::from_grams(grams);
    EventKind::RulesChanged {
        rules: Box::new(rules),
        decision: Override::new("Martin", "The 0.625 kg plates are missing").unwrap(),
    }
}

#[test]
fn raises_identical_record_by_jump_in_force() {
    let entries = [contender(1), contender(2)];
    let declared = [record_pull(1), record_pull(2), good_pull(1)];
    let change = [minimum_pull_jump_changed(2_500)];

    let changed_before_lift = declared.iter().chain(&change).cloned();
    assert_eq!(pull_load(&entries, changed_before_lift, 2), 62_500);

    let lifted = [good_pull(2)];
    let changed_after_lift = declared.iter().chain(&lifted).chain(&change).cloned();
    assert_eq!(pull_load(&entries, changed_after_lift, 2), 61_250);
}
