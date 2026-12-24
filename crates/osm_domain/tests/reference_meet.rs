mod common;
mod fixtures;

use chrono::NaiveDate;
use std::collections::HashMap;

use fixtures::{ALVES, BAUER, COSTA, DUPONT, EVANS, FLIGHT_A, FLIGHT_B, kg, reference_meet};
use osm_domain::{
    AttemptTable, EventKind, Lift, class_places, lifting_order, validate_declaration,
    validate_entry,
};

#[test]
fn computes_reference_meet_results() {
    let meet = reference_meet();
    let attempts = AttemptTable::from_events(&meet.entries, &meet.rules, &meet.events);

    let expected = [
        (
            ALVES,
            [Some(20.0), Some(60.0), Some(100.0), Some(180.0)],
            Some(360.0),
        ),
        (
            BAUER,
            [Some(25.0), Some(65.0), Some(95.0), Some(190.0)],
            Some(375.0),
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

    assert_eq!(
        class_places(&meet.entries, &attempts, &meet.rules.format),
        HashMap::from([(BAUER, 1), (ALVES, 2), (EVANS, 3), (COSTA, 4)])
    );
}

#[test]
fn orders_reference_meet_first_pulls() {
    let mut meet = reference_meet();
    meet.events.retain(
        |event| matches!(event.kind, EventKind::Declared(declared) if declared.attempt.number.get() == 1),
    );
    let attempts = AttemptTable::from_events(&meet.entries, &meet.rules, &meet.events);

    for (flight, expected) in [
        (FLIGHT_A, vec![EVANS, ALVES, BAUER]),
        (FLIGHT_B, vec![COSTA, DUPONT]),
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
        let attempts = AttemptTable::from_events(&meet.entries, &meet.rules, &meet.events[..index]);
        let result = validate_declaration(&meet.entries, &attempts, &meet.rules, declaration);
        assert_eq!(result.is_err(), forced, "{declaration:?}: {result:?}");
    }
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
        assert!(!entry.is_out_of_class(&meet.rules), "{}", entry.name);
    }
}
