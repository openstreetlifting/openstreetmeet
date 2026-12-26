mod common;

use std::collections::HashMap;
use std::num::NonZeroU8;

use common::{inventory, replay, rules};
use osm_domain::{
    AttemptId, AttemptTable, Declaration, EntryId, Event, EventId, EventKind, Format, Judgment,
    Lift, Mass, Meet, MeetStarted, Override, RuleViolation, Rules, validate_declaration,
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
        replay(&[], &rules, &events).get(attempt).judgment,
        Some(Judgment::NoLift {
            reason: Some("Depth".to_owned())
        })
    );
}

fn declared(attempt: AttemptId, load: Mass) -> AttemptTable {
    replay(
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
                targets_record: false,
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
            targets_record: false,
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
            targets_record: false,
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

const fn dip(number: u8, grams: i32) -> Declaration {
    Declaration {
        attempt: attempt(Lift::Dip, number),
        load: Mass::from_grams(grams),
        targets_record: false,
    }
}

fn minimum_dip_jump(grams: i32) -> Rules {
    let mut rules = rules([Lift::Dip]);
    rules.lifts.dip.minimum_jump = Mass::from_grams(grams);
    rules
}

fn rules_changed(rules: Rules) -> EventKind {
    EventKind::RulesChanged {
        rules: Box::new(rules),
        decision: Override::new("Martin", "The 0.625 kg plates are missing").unwrap(),
    }
}

/// Returns a dip meet with a minimum jump of 1.25 kg.
fn dip_meet(kinds: impl IntoIterator<Item = EventKind>) -> Meet {
    let mut meet = Meet::new(minimum_dip_jump(1_250), Vec::new(), inventory());
    for event in log(kinds) {
        meet.record(event);
    }
    meet
}

#[test]
fn keeps_corrected_events_and_rule_changes_in_log() {
    let first_dip = attempt(Lift::Dip, 1);
    let kinds = [
        EventKind::Declared(dip(1, 45_000)),
        EventKind::LoadCorrected {
            attempt: first_dip,
            load: Mass::from_grams(40_000),
        },
        EventKind::Judged {
            attempt: first_dip,
            judgment: Judgment::GoodLift,
        },
        EventKind::JudgmentCorrected {
            attempt: first_dip,
            judgment: Judgment::NoLift { reason: None },
        },
        rules_changed(minimum_dip_jump(2_500)),
    ];

    assert_eq!(dip_meet(kinds.clone()).events(), log(kinds));
}

#[test]
fn replaces_rules_before_start() {
    let mut meet = dip_meet([EventKind::Declared(dip(1, 40_000))]);
    let new_rules = minimum_dip_jump(2_500);

    assert_eq!(meet.set_rules(new_rules.clone()), Ok(()));
    assert_eq!(meet.rules(), &new_rules);
}

#[test]
fn refuses_to_replace_rules_after_start() {
    let judged = EventKind::Judged {
        attempt: attempt(Lift::Dip, 1),
        judgment: Judgment::GoodLift,
    };
    for first_event in [judged, rules_changed(minimum_dip_jump(5_000))] {
        let mut meet = dip_meet([first_event]);
        let rules = meet.rules().clone();

        assert_eq!(meet.set_rules(minimum_dip_jump(2_500)), Err(MeetStarted));
        assert_eq!(meet.rules(), &rules);
    }
}

#[test]
fn applies_last_recorded_rules() {
    let last = minimum_dip_jump(5_000);
    let meet = dip_meet([
        rules_changed(minimum_dip_jump(2_500)),
        rules_changed(last.clone()),
    ]);
    assert_eq!(meet.rules(), &last);
}

#[test]
fn keeps_accepted_declaration_after_rule_change() {
    let meet = dip_meet([
        EventKind::Declared(dip(1, 40_000)),
        EventKind::Declared(dip(2, 41_250)),
        rules_changed(minimum_dip_jump(2_500)),
    ]);
    let attempts = meet.attempts();
    let third_dip =
        |grams| validate_declaration(&meet.entries, &attempts, meet.rules(), dip(3, grams));

    let second_dip = attempts.get(attempt(Lift::Dip, 2));
    assert_eq!(second_dip.load, Some(Mass::from_grams(41_250)));
    assert_eq!(
        third_dip(42_500),
        Err(RuleViolation::JumpTooSmall {
            minimum: Mass::from_grams(2_500)
        })
    );
    assert_eq!(third_dip(43_750), Ok(()));
}
