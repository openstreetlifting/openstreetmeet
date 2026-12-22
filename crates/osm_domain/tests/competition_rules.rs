use osm_domain::{Format, Lift};

#[test]
fn full_total() {
    assert_eq!(
        Format::FullTotal.lifts(),
        [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat]
    );
}

#[test]
fn single_lift_meet() {
    assert_eq!(Format::SingleLift(Lift::Pull).lifts(), [Lift::Pull]);
}
