mod common;
mod fixtures;

use chrono::NaiveDate;
use std::collections::HashMap;

use common::replay;
use fixtures::{
    ALVES, BAUER, COSTA, DUPONT, EVANS, FAURE, FLIGHT_A, FLIGHT_B, FLIGHT_C, GARCIA, HOFFMANN,
    IVANOV, kg, reference_meet,
};
use osm_domain::{
    EventKind, Lift, class_places, cross_class_places, lifting_order, validate_appeal,
    validate_declaration, validate_entry,
};

#[test]
fn computes_reference_meet_results() {
    let meet = reference_meet();
    let attempts = replay(&meet.entries, &meet.rules, &meet.events);

    let expected = [
        (
            ALVES,
            [Some(20.0), Some(60.0), Some(105.0), Some(202.5)],
            Some(387.5),
        ),
        (
            BAUER,
            [Some(25.0), Some(65.0), Some(106.25), Some(190.0)],
            Some(386.25),
        ),
        (
            COSTA,
            [Some(0.0), Some(50.0), Some(80.0), Some(150.0)],
            Some(280.0),
        ),
        (DUPONT, [Some(15.0), Some(55.0), None, Some(170.0)], None),
        (
            EVANS,
            [Some(10.0), Some(57.5), Some(90.0), Some(160.0)],
            Some(317.5),
        ),
        (
            FAURE,
            [Some(30.0), Some(75.0), Some(120.0), Some(225.0)],
            Some(450.0),
        ),
        (
            GARCIA,
            [Some(25.0), Some(80.0), Some(125.0), Some(220.0)],
            Some(450.0),
        ),
        (
            HOFFMANN,
            [Some(35.0), Some(85.0), Some(130.0), Some(240.0)],
            Some(490.0),
        ),
        (
            IVANOV,
            [Some(32.5), Some(82.5), Some(127.5), Some(232.5)],
            Some(475.0),
        ),
    ];
    for (athlete, best_lifts, total) in expected {
        let lifts = meet.rules.format.lifts().iter();
        let actual: Vec<_> = lifts
            .map(|&lift| attempts.best_lift(athlete, lift))
            .collect();
        assert_eq!(actual, best_lifts.map(|best| best.map(kg)), "{athlete:?}");
        assert_eq!(
            attempts.total(athlete, &meet.rules.format),
            total.map(kg),
            "{athlete:?}"
        );
    }
}

#[test]
fn ranks_reference_meet_by_class() {
    let meet = reference_meet();
    let attempts = replay(&meet.entries, &meet.rules, &meet.events);

    assert_eq!(
        class_places(&meet.entries, &attempts, &meet.rules),
        HashMap::from([
            (ALVES, 1),
            (BAUER, 2),
            (EVANS, 3),
            (COSTA, 4),
            (GARCIA, 1),
            (FAURE, 2),
        ])
    );
}

#[test]
fn ranks_reference_meet_across_classes() {
    let meet = reference_meet();
    let attempts = replay(&meet.entries, &meet.rules, &meet.events);

    assert_eq!(
        cross_class_places(&meet.entries, &attempts, &meet.rules),
        HashMap::from([
            (GARCIA, 1),
            (FAURE, 2),
            (ALVES, 3),
            (BAUER, 4),
            (EVANS, 5),
            (COSTA, 6),
        ])
    );
}

#[test]
fn orders_reference_meet_first_pulls() {
    let mut meet = reference_meet();
    meet.events.retain(
        |event| matches!(event.kind, EventKind::Declared(declared) if declared.attempt.number.get() == 1),
    );
    let attempts = replay(&meet.entries, &meet.rules, &meet.events);

    for (flight, expected) in [
        (FLIGHT_A, vec![EVANS, ALVES, BAUER]),
        (FLIGHT_B, vec![COSTA, DUPONT]),
        (FLIGHT_C, vec![FAURE, GARCIA, IVANOV, HOFFMANN]),
    ] {
        let order = lifting_order(&meet.entries, &attempts, &meet.rules, flight, Lift::Pull);
        let athletes: Vec<_> = order.iter().map(|attempt| attempt.entry).collect();
        assert_eq!(athletes, expected, "{flight:?}");
    }
}

#[test]
fn validates_reference_meet_declarations() {
    let meet = reference_meet();
    for (index, event) in meet.events.iter().enumerate() {
        let (declaration, forced) = match event.kind {
            EventKind::Declared(declaration) => (declaration, false),
            EventKind::DeclarationForced { declaration, .. } => (declaration, true),
            _ => continue,
        };
        let attempts = replay(&meet.entries, &meet.rules, &meet.events[..index]);
        let result = validate_declaration(&meet.entries, &attempts, &meet.rules, declaration);
        assert_eq!(result.is_err(), forced, "{declaration:?}: {result:?}");
    }
}

#[test]
fn counts_reference_meet_appeals() {
    let meet = reference_meet();
    for (index, event) in meet.events.iter().enumerate() {
        if let EventKind::Appealed { attempt, .. } = event.kind {
            let attempts = replay(&meet.entries, &meet.rules, &meet.events[..index]);
            assert_eq!(validate_appeal(&attempts, &meet.rules, attempt), Ok(()));
        }
    }

    let attempts = replay(&meet.entries, &meet.rules, &meet.events);
    assert_eq!(attempts.appeals_left(ALVES, &meet.rules), 1);
    assert_eq!(attempts.appeals_left(DUPONT, &meet.rules), 0);
}

#[test]
fn validates_reference_meet_entries() {
    let meet = reference_meet();
    let meet_date = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
    for entry in &meet.entries {
        assert_eq!(
            validate_entry(entry, &meet.rules, meet_date),
            Ok(()),
            "{}",
            entry.name
        );
        assert_eq!(
            entry.is_out_of_class(&meet.rules),
            entry.id == IVANOV,
            "{}",
            entry.name
        );
    }
}
