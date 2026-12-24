mod common;

use std::num::NonZeroU8;

use common::rules;
use osm_domain::{
    AttemptId, AttemptTable, Declaration, Entry, EntryError, EntryId, Event, EventId, EventKind,
    Flight, Lift, Mass, Rules, Sex, WeightClass, WeightClasses, lifting_order, validate_entry,
};

const FLIGHT: Flight = Flight {
    day: NonZeroU8::MIN,
    platform: 2,
    letter: 'B',
};

const OPENER: AttemptId = AttemptId {
    entry: EntryId(1),
    lift: Lift::Pull,
    number: NonZeroU8::MIN,
};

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
    let validate = |sex, class| validate_entry(&athlete(sex, class), &rules);
    let unknown = Err(EntryError::UnknownWeightClass);

    assert_eq!(validate(Sex::M, up_to(73)), Ok(()));
    assert_eq!(validate(Sex::M, over(101)), Ok(()));
    assert_eq!(validate(Sex::M, up_to(74)), unknown);
    assert_eq!(validate(Sex::M, over(94)), unknown);
    assert_eq!(validate(Sex::F, up_to(73)), unknown);
    assert_eq!(validate(Sex::Mx, up_to(73)), unknown);
}

#[test]
fn starts_each_class_at_limit_of_class_below() {
    let classes = &rules([Lift::Pull]).weight_classes[&Sex::M];
    let kg = |kg: i32| Some(Mass::from_grams(kg * 1_000));

    assert_eq!(classes.lower_limit(up_to(66)), None);
    assert_eq!(classes.lower_limit(up_to(73)), kg(66));
    assert_eq!(classes.lower_limit(over(101)), kg(101));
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
fn accepts_any_heavier_bodyweight_in_open_class() {
    assert!(!is_out_of_class(over(101), Some(0), 150_000));
    assert!(is_out_of_class(over(101), Some(0), 101_000));
}

#[test]
fn keeps_athlete_in_class_until_weighed() {
    assert!(!athlete(Sex::M, up_to(73)).is_out_of_class(&rules([Lift::Pull])));
}
