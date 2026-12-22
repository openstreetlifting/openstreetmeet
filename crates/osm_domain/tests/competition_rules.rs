use osm_domain::{Format, Lift};

#[test]
fn full_total() {
    let format = Format::new([Lift::Squat, Lift::Dip, Lift::Pull, Lift::MuscleUp]).unwrap();
    assert_eq!(
        format.lifts(),
        [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat]
    );
}

#[test]
fn single_lift_meet() {
    let format = Format::new([Lift::Pull]).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull]);
}

#[test]
fn pull_and_dip_meet() {
    let format = Format::new([Lift::Dip, Lift::Pull]).unwrap();
    assert_eq!(format.lifts(), [Lift::Pull, Lift::Dip]);
}

#[test]
fn format_without_lifts() {
    assert_eq!(Format::new([]), None);
}
