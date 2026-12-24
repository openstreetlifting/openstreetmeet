mod common;

use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::rules;
use osm_domain::{
    AgeRange, AgeReference, AttemptId, AttemptTable, Declaration, Division, Entry, EntryError,
    EntryId, Event, EventId, EventKind, Flight, Lift, Mass, Rules, Sex, WeightClass, WeightClasses,
    lifting_order, validate_entry,
};

const FLIGHT: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 2,
    letter: 'B',
};

const MEET_DATE: NaiveDate = date(2027, 3, 1);

const OPENER: AttemptId = AttemptId {
    entry: EntryId(1),
    lift: Lift::Pull,
    number: NonZeroU8::MIN,
};

const fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

const fn up_to(kg: i32) -> WeightClass {
    WeightClass::UpTo(Mass::from_grams(kg * 1_000))
}

const fn over(kg: i32) -> WeightClass {
    WeightClass::Over(Mass::from_grams(kg * 1_000))
}

fn athlete(sex: Sex, weight_class: WeightClass) -> Entry {
    Entry {
        id: EntryId(1),
        name: "Alves".to_owned(),
        sex,
        weight_class,
        date_of_birth: NaiveDate::default(),
        division: "Open".to_owned(),
        bodyweight: None,
        flight: None,
    }
}

/// Returns the pull order of a flight for one athlete assigned to `assigned`.
fn order(assigned: Option<Flight>, flight: Flight) -> Vec<AttemptId> {
    let entry = Entry {
        flight: assigned,
        ..athlete(Sex::M, up_to(73))
    };
    let attempts = AttemptTable::from_events(
        &[],
        &rules([Lift::Pull]),
        &[Event {
            id: EventId {
                platform: 2,
                seq: 1,
            },
            timestamp_ms: 0,
            kind: EventKind::Declared(Declaration {
                attempt: OPENER,
                load: Mass::from_grams(50_000),
                targets_record: false,
            }),
        }],
    );
    lifting_order(
        &[entry],
        &attempts,
        &rules([Lift::Pull]),
        flight,
        Lift::Pull,
    )
}

#[test]
fn lists_entry_only_in_its_flight() {
    assert_eq!(order(Some(FLIGHT), FLIGHT), [OPENER]);

    let next_day = NonZeroU8::new(2).unwrap();
    for other in [
        Flight {
            day: next_day,
            ..FLIGHT
        },
        Flight {
            platform: 1,
            ..FLIGHT
        },
        Flight {
            letter: 'A',
            ..FLIGHT
        },
    ] {
        assert_eq!(order(Some(FLIGHT), other), []);
    }
}

#[test]
fn omits_entry_without_flight() {
    assert_eq!(order(None, FLIGHT), []);
}

#[test]
fn rejects_weight_class_unknown_for_sex() {
    let rules = rules([Lift::Pull]);
    let validate = |sex, class| validate_entry(&athlete(sex, class), &rules, MEET_DATE);
    let unknown = Err(EntryError::UnknownWeightClass);

    assert_eq!(validate(Sex::M, up_to(73)), Ok(()));
    assert_eq!(validate(Sex::M, over(101)), Ok(()));
    assert_eq!(validate(Sex::M, up_to(74)), unknown);
    assert_eq!(validate(Sex::M, over(94)), unknown);
    assert_eq!(validate(Sex::F, up_to(73)), unknown);
    assert_eq!(validate(Sex::Mx, up_to(73)), unknown);
}

#[test]
fn sorts_weight_classes_and_adds_open_class() {
    let classes = WeightClasses::new([73, 66, 73].map(|kg| Mass::from_grams(kg * 1_000)));
    assert!(classes.iter().eq([up_to(66), up_to(73), over(73)]));
    assert_eq!(WeightClasses::new([]).iter().count(), 0);
}

/// Returns whether a man of the given bodyweight is out of a class.
fn is_out_of_class(class: WeightClass, lower_tolerance: Option<i32>, grams: i32) -> bool {
    let rules = Rules {
        lower_tolerance: lower_tolerance.map(Mass::from_grams),
        ..rules([Lift::Pull])
    };
    let entry = Entry {
        bodyweight: Some(Mass::from_grams(grams)),
        ..athlete(Sex::M, class)
    };
    entry.is_out_of_class(&rules)
}

#[test]
fn excludes_bodyweight_above_upper_tolerance() {
    assert!(!is_out_of_class(up_to(73), None, 73_100));
    assert!(is_out_of_class(up_to(73), None, 73_200));
}

#[test]
fn excludes_bodyweight_below_lower_tolerance() {
    assert!(!is_out_of_class(up_to(73), Some(100), 66_000));
    assert!(is_out_of_class(up_to(73), Some(100), 65_900));
}

#[test]
fn excludes_lower_limit_without_margin() {
    assert!(is_out_of_class(up_to(73), Some(0), 66_000));
    assert!(!is_out_of_class(up_to(73), Some(0), 66_050));
}

#[test]
fn ignores_lower_limit_without_lower_tolerance() {
    assert!(!is_out_of_class(up_to(73), None, 60_000));
}

#[test]
fn accepts_any_lighter_bodyweight_in_lightest_class() {
    assert!(!is_out_of_class(up_to(66), Some(0), 50_000));
}

#[test]
fn accepts_any_heavier_bodyweight_in_open_class() {
    assert!(!is_out_of_class(over(101), Some(0), 150_000));
    assert!(is_out_of_class(over(101), Some(0), 101_000));
}

#[test]
fn keeps_athlete_in_class_until_weighed() {
    assert!(!athlete(Sex::M, up_to(73)).is_out_of_class(&rules([Lift::Pull])));
}

/// Enters an athlete in a meet with Open (18 to 35) and Master (35 and up).
fn enter(
    division: &str,
    date_of_birth: NaiveDate,
    age_reference: AgeReference,
) -> Result<(), EntryError> {
    let rules = Rules {
        divisions: [("Open", 18, Some(35)), ("Master", 35, None)]
            .map(|(name, min, max)| Division {
                name: name.to_owned(),
                age: Some(AgeRange { min, max }),
            })
            .to_vec(),
        age_reference,
        ..rules([Lift::Pull])
    };
    let entry = Entry {
        division: division.to_owned(),
        date_of_birth,
        ..athlete(Sex::M, up_to(73))
    };
    validate_entry(&entry, &rules, MEET_DATE)
}

#[test]
fn rejects_unknown_division() {
    let born = date(2000, 1, 1);
    assert_eq!(
        enter("Junior", born, AgeReference::MeetDate),
        Err(EntryError::UnknownDivision)
    );
}

#[test]
fn moves_athlete_to_next_division_on_birthday() {
    let enter = |division, born| enter(division, born, AgeReference::MeetDate);
    let outside = Err(EntryError::OutsideAgeRange);

    let turns_35_on_meet_date = date(1992, 3, 1);
    assert_eq!(enter("Open", turns_35_on_meet_date), outside);
    assert_eq!(enter("Master", turns_35_on_meet_date), Ok(()));

    let turns_35_the_day_after = date(1992, 3, 2);
    assert_eq!(enter("Open", turns_35_the_day_after), Ok(()));
    assert_eq!(enter("Master", turns_35_the_day_after), outside);
}

#[test]
fn rejects_athlete_younger_than_division() {
    let enter = |born| enter("Open", born, AgeReference::MeetDate);
    assert_eq!(enter(date(2009, 3, 1)), Ok(()));
    assert_eq!(enter(date(2009, 3, 2)), Err(EntryError::OutsideAgeRange));
}

#[test]
fn computes_age_from_birth_year() {
    let enter = |division| enter(division, date(1992, 12, 31), AgeReference::BirthYear);
    assert_eq!(enter("Master"), Ok(()));
    assert_eq!(enter("Open"), Err(EntryError::OutsideAgeRange));
}

#[test]
fn rejects_birth_after_meet() {
    for age_reference in [AgeReference::MeetDate, AgeReference::BirthYear] {
        assert_eq!(
            enter("Open", date(2028, 1, 1), age_reference),
            Err(EntryError::OutsideAgeRange)
        );
    }
}
