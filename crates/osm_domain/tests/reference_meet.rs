mod fixtures;

use std::collections::HashMap;

use fixtures::{ALVES, BAUER, COSTA, DUPONT, EVANS, kg, reference_meet};
use osm_domain::{AttemptTable, class_places};

#[test]
fn reference_meet_results() {
    let meet = reference_meet();
    let attempts = AttemptTable::from_events(&meet.events);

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
        let lifts = meet.format.lifts().iter();
        let actual: Vec<_> = lifts
            .map(|&lift| attempts.best_lift(athlete, lift))
            .collect();
        assert_eq!(actual, best_lifts.map(|best| best.map(kg)), "{athlete:?}");
        assert_eq!(
            attempts.total(athlete, &meet.format),
            total.map(kg),
            "{athlete:?}"
        );
    }

    assert_eq!(
        class_places(&meet.entries, &attempts, &meet.format),
        HashMap::from([(BAUER, 1), (ALVES, 2), (EVANS, 3), (COSTA, 4)])
    );
}
