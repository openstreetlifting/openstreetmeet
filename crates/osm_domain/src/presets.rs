use std::collections::HashMap;
use std::num::NonZeroU8;

use crate::{
    AgeRange, Division, Format, Lift, LiftRules, Mass, OrderTieBreak, PerLift, RankTieBreak,
    RankingFormula, RisEdition, Rules, Sex, WeightClasses,
};

/// A named set of rules to start a meet from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    pub name: String,
    /// The rulebook the rules follow, if any.
    pub reference: Option<String>,
    pub rules: Rules,
}

/// Returns the presets shipped with the crate.
#[must_use]
pub fn presets() -> Vec<Preset> {
    vec![final_rep_2027(), fnsl_2026()]
}

/// Returns the preset to use when the organizer has not chosen one.
#[must_use]
pub fn default_preset() -> Preset {
    final_rep_2027()
}

fn final_rep_2027() -> Preset {
    let upper_body = LiftRules {
        minimum_opener: Mass::from_grams(1_250),           // §1o
        minimum_jump: Mass::from_grams(1_250),             // §1p
        record_micro_jumps: grams([250, 500, 750, 1_000]), // §1r
        change_limits: HashMap::new(),
    };
    let squat = LiftRules {
        minimum_opener: Mass::from_grams(0),
        minimum_jump: Mass::from_grams(2_500), // §1p
        record_micro_jumps: grams([500, 1_000, 1_500, 2_000]), // §1r
        change_limits: HashMap::from([(THREE, 2)]), // §5f
    };
    Preset {
        name: "FinalRep 2027.1".to_owned(),
        reference: Some("FinalRep Rulebook, version 27.1".to_owned()),
        rules: Rules {
            format: Format::full_total(), // §1c
            attempts_per_lift: THREE,     // §1e
            lifts: PerLift {
                muscle_up: upper_body.clone(),
                pull: upper_body.clone(),
                dip: upper_body,
                squat,
            },
            decrease_allowed: false,
            round_decrease_allowed: false,    // §5b
            weight_classes: weight_classes(), // §2k
            divisions: vec![Division {
                name: "Open".to_owned(),
                age: None,
            }],
            upper_tolerance: Mass::from_grams(100),     // §2h
            lower_tolerance: Some(Mass::from_grams(0)), // §2j
            appeals_per_athlete: 1,                     // §4.1e
            no_lift_reasons: no_lift_reasons(),         // §6
            lifting_order_tie_breaks: vec![OrderTieBreak::PreviousOrder, OrderTieBreak::Bodyweight],
            ranking_formula: RankingFormula::Ris(RisEdition::V2026),
            ranking_tie_breaks: vec![
                RankTieBreak::Bodyweight,        // §1h
                RankTieBreak::FirstToReachTotal, // §1i
            ],
        },
    }
}

fn fnsl_2026() -> Preset {
    let upper_body = LiftRules {
        minimum_opener: Mass::from_grams(1_250),           // §9.3
        minimum_jump: Mass::from_grams(1_250),             // §9.4
        record_micro_jumps: grams([250, 500, 750, 1_000]), // §9.4
        change_limits: HashMap::new(),
    };
    let squat = LiftRules {
        minimum_opener: Mass::from_grams(25_000), // §9.3
        minimum_jump: Mass::from_grams(2_500),    // §9.4
        record_micro_jumps: grams([500, 1_000, 1_500, 2_000]), // §9.4
        change_limits: HashMap::new(),
    };
    Preset {
        name: "FNSL March 2026".to_owned(),
        reference: Some("Règlement FNSL, mars 2026".to_owned()),
        rules: Rules {
            format: Format::full_total(), // §5.2
            attempts_per_lift: THREE,     // §9.1
            lifts: PerLift {
                muscle_up: LiftRules {
                    minimum_opener: Mass::from_grams(0), // §9.3
                    ..upper_body.clone()
                },
                pull: upper_body.clone(),
                dip: upper_body,
                squat,
            },
            decrease_allowed: false, // §9.3
            round_decrease_allowed: false,
            weight_classes: weight_classes(), // §5.1a
            divisions: vec![
                Division {
                    name: "Open".to_owned(),
                    age: Some(AgeRange {
                        min: 18,
                        max: Some(35),
                    }), // §5.1b
                },
                Division {
                    name: "Master".to_owned(),
                    age: Some(AgeRange { min: 35, max: None }), // §5.1b
                },
            ],
            upper_tolerance: Mass::from_grams(100),       // §6
            lower_tolerance: Some(Mass::from_grams(100)), // §6
            appeals_per_athlete: 1,                       // §10.4
            no_lift_reasons: no_lift_reasons(),           // §11
            lifting_order_tie_breaks: vec![OrderTieBreak::PreviousOrder, OrderTieBreak::Bodyweight],
            ranking_formula: RankingFormula::Ris(RisEdition::V2026),
            ranking_tie_breaks: vec![RankTieBreak::Bodyweight, RankTieBreak::FirstToReachTotal], // §7
        },
    }
}

const THREE: NonZeroU8 = NonZeroU8::new(3).unwrap();

fn grams<const N: usize>(grams: [i32; N]) -> Vec<Mass> {
    grams.map(Mass::from_grams).to_vec()
}

fn weight_classes() -> HashMap<Sex, WeightClasses> {
    HashMap::from([
        (
            Sex::F,
            WeightClasses::new(grams([52_000, 57_000, 63_000, 70_000])),
        ),
        (
            Sex::M,
            WeightClasses::new(grams([66_000, 73_000, 80_000, 87_000, 94_000, 101_000])),
        ),
    ])
}

fn no_lift_reasons() -> HashMap<Lift, Vec<String>> {
    let every_lift = [
        "Failed attempt",
        "Signal",
        "Downward motion",
        "Time limit",
        "Forbidden equipment",
    ];
    let muscle_up: &[_] = &[
        "Lockout",
        "Kipping",
        "Loss of control",
        "Scapula movement",
        "False grip",
        "Bent arms",
        "Chicken wing",
    ];
    let pull: &[_] = &["Kipping", "Scapula movement"];
    let dip: &[_] = &[
        "Lockout",
        "Kipping",
        "Loss of control",
        "Shoulder depth",
        "Hip depth",
    ];
    let squat: &[_] = &[
        "Lockout",
        "Depth",
        "Foot movement",
        "Spotter contact",
        "Arm support",
        "Pause in the descent",
        "Dropped barbell",
    ];
    [
        (Lift::MuscleUp, muscle_up),
        (Lift::Pull, pull),
        (Lift::Dip, dip),
        (Lift::Squat, squat),
    ]
    .into_iter()
    .map(|(lift, reasons)| {
        let reasons = every_lift.iter().chain(reasons);
        (lift, reasons.map(|&reason| reason.to_owned()).collect())
    })
    .collect()
}
