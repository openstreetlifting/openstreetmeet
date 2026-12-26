use std::num::NonZeroU8;

use chrono::NaiveDate;
use osm_domain::{
    AttemptId, AttemptTable, Bar, Declaration, Entry, EntryError, EntryId, Event, EventId,
    EventKind, Inventory, Lift, Mass, Meet, OrderTieBreak, RankingFormula, RisEdition,
    RuleViolation, Rules, Sex, WeightClass, default_preset, presets, validate_declaration,
    validate_entry,
};

const fn attempt(lift: Lift, number: u8) -> AttemptId {
    AttemptId {
        entry: EntryId(1),
        lift,
        number: NonZeroU8::new(number).unwrap(),
    }
}

const fn inventory() -> Inventory {
    Inventory {
        bar: Bar {
            weight: Mass::from_grams(20_000),
            collars: Mass::from_grams(5_000),
        },
        plates: Vec::new(),
    }
}

/// Checks a load after the given loads were declared, one event each.
fn declare(
    rules: &Rules,
    earlier: &[(AttemptId, i32)],
    attempt: AttemptId,
    grams: i32,
) -> Result<(), RuleViolation> {
    let declaration = |attempt, grams| Declaration {
        attempt,
        load: Mass::from_grams(grams),
        targets_record: false,
    };
    let mut meet = Meet::new(rules.clone(), Vec::new(), inventory());
    for (seq, &(attempt, grams)) in (1..).zip(earlier) {
        meet.record(Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: 0,
            kind: EventKind::Declared(declaration(attempt, grams)),
        });
    }
    validate_declaration(&[], &meet.attempts(), rules, declaration(attempt, grams))
}

fn fnsl() -> Rules {
    let preset = presets()
        .into_iter()
        .find(|preset| preset.name == "FNSL March 2026");
    preset.unwrap().rules
}

fn weighed(grams: i32) -> Entry {
    Entry {
        id: EntryId(1),
        name: "Alves".to_owned(),
        sex: Sex::M,
        date_of_birth: NaiveDate::default(),
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: Some(Mass::from_grams(grams)),
        flight: None,
    }
}

#[test]
fn defaults_to_final_rep() {
    assert_eq!(default_preset().name, "FinalRep 2027.1");
    assert!(presets().contains(&default_preset()));
}

#[test]
fn checks_loads_against_final_rep() {
    let rules = default_preset().rules;
    let [first, second] = [1, 2].map(|number| attempt(Lift::Squat, number));
    let too_small = |grams| {
        Err(RuleViolation::JumpTooSmall {
            minimum: Mass::from_grams(grams),
        })
    };

    let squat = |grams| declare(&rules, &[(first, 100_000)], second, grams);
    assert_eq!(squat(101_250), too_small(2_500));
    assert_eq!(squat(102_500), Ok(()));

    for lift in [Lift::MuscleUp, Lift::Pull, Lift::Dip] {
        let [first, second] = [1, 2].map(|number| attempt(lift, number));
        assert_eq!(
            declare(&rules, &[], first, 0),
            Err(RuleViolation::BelowMinimumOpener {
                minimum: Mass::from_grams(1_250)
            })
        );
        let next = |grams| declare(&rules, &[(first, 20_000)], second, grams);
        assert_eq!(next(21_000), too_small(1_250));
        assert_eq!(next(21_250), Ok(()));
    }
}

#[test]
fn limits_final_rep_third_squat_to_two_changes() {
    let rules = default_preset().rules;
    let third = attempt(Lift::Squat, 3);
    let declared = [(third, 180_000), (third, 182_500), (third, 185_000)];

    assert_eq!(declare(&rules, &declared[..2], third, 185_000), Ok(()));
    assert_eq!(
        declare(&rules, &declared, third, 187_500),
        Err(RuleViolation::TooManyChanges { maximum: 2 })
    );
}

#[test]
fn checks_loads_against_fnsl() {
    let rules = fnsl();
    let opener = |lift, grams| declare(&rules, &[], attempt(lift, 1), grams);
    let below = |grams| {
        Err(RuleViolation::BelowMinimumOpener {
            minimum: Mass::from_grams(grams),
        })
    };

    assert_eq!(opener(Lift::MuscleUp, 0), Ok(()));
    for lift in [Lift::Pull, Lift::Dip] {
        assert_eq!(opener(lift, 0), below(1_250));
        assert_eq!(opener(lift, 1_250), Ok(()));
    }
    assert_eq!(opener(Lift::Squat, 22_500), below(25_000));
    assert_eq!(opener(Lift::Squat, 25_000), Ok(()));

    assert_eq!(rules.lifts.squat.minimum_jump, Mass::from_grams(2_500));
    for lift in [Lift::MuscleUp, Lift::Pull, Lift::Dip] {
        assert_eq!(rules.lifts[lift].minimum_jump, Mass::from_grams(1_250));
    }
}

#[test]
fn allows_any_number_of_changes_on_fnsl_third_squat() {
    let third = attempt(Lift::Squat, 3);
    let declared = [180_000, 182_500, 185_000, 187_500].map(|grams| (third, grams));

    assert_eq!(declare(&fnsl(), &declared, third, 190_000), Ok(()));
}

#[test]
fn checks_bodyweight_against_final_rep_class() {
    let rules = default_preset().rules;
    let is_out_of_class = |grams| weighed(grams).is_out_of_class(&rules);

    assert!(is_out_of_class(66_000));
    assert!(!is_out_of_class(66_050));
    assert!(!is_out_of_class(73_100));
    assert!(is_out_of_class(73_150));
}

#[test]
fn checks_bodyweight_against_fnsl_class() {
    let rules = fnsl();
    let is_out_of_class = |grams| weighed(grams).is_out_of_class(&rules);

    assert!(is_out_of_class(65_900));
    assert!(!is_out_of_class(65_950));
    assert!(!is_out_of_class(73_100));
    assert!(is_out_of_class(73_150));
}

#[test]
fn checks_age_against_fnsl_division() {
    let meet_date = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    let enter = |division: &str, age| {
        let entry = Entry {
            date_of_birth: NaiveDate::from_ymd_opt(2026 - age, 6, 1).unwrap(),
            division: division.to_owned(),
            ..weighed(70_000)
        };
        validate_entry(&entry, &fnsl(), meet_date)
    };

    assert_eq!(enter("Open", 17), Err(EntryError::OutsideAgeRange));
    assert_eq!(enter("Open", 18), Ok(()));
    assert_eq!(enter("Open", 34), Ok(()));
    assert_eq!(enter("Open", 35), Err(EntryError::OutsideAgeRange));
    assert_eq!(enter("Master", 34), Err(EntryError::OutsideAgeRange));
    assert_eq!(enter("Master", 35), Ok(()));
}

#[test]
fn fills_gaps_of_the_rulebooks() {
    for preset in presets() {
        let rules = preset.rules;
        assert_eq!(
            rules.lifting_order_tie_breaks,
            [OrderTieBreak::PreviousOrder, OrderTieBreak::Bodyweight]
        );
        assert_eq!(
            rules.ranking_formula,
            RankingFormula::Ris(RisEdition::V2026)
        );
        assert!(!rules.round_decrease_allowed);
        assert_eq!(
            declare(
                &rules,
                &[(attempt(Lift::Dip, 1), 40_000)],
                attempt(Lift::Dip, 2),
                37_500
            ),
            Err(RuleViolation::LoadDecrease {
                previous: Mass::from_grams(40_000)
            })
        );
    }
}

#[test]
fn offers_no_lift_reasons_of_the_lift() {
    for preset in presets() {
        let dip = &preset.rules.no_lift_reasons[&Lift::Dip];
        assert!(dip.iter().any(|reason| reason == "Shoulder depth"));
        assert!(dip.iter().any(|reason| reason == "Time limit"));
        assert!(!dip.iter().any(|reason| reason == "Chicken wing"));
    }
}

#[test]
fn edits_one_value_after_applying_preset() {
    let maximum = NonZeroU8::new(2).unwrap();
    let mut meet = Meet::new(default_preset().rules, Vec::new(), inventory());
    let edited = Rules {
        attempts_per_lift: maximum,
        ..meet.rules().clone()
    };
    meet.set_rules(edited).unwrap();

    let declaration = Declaration {
        attempt: attempt(Lift::Dip, 3),
        load: Mass::from_grams(40_000),
        targets_record: false,
    };
    assert_eq!(
        validate_declaration(&[], &AttemptTable::default(), meet.rules(), declaration),
        Err(RuleViolation::TooManyAttempts { maximum })
    );
    assert_eq!(meet.rules().lifts, default_preset().rules.lifts);
}
