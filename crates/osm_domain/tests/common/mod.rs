use std::collections::HashMap;
use std::num::NonZeroU8;

use osm_domain::{
    AttemptTable, Bar, Division, Entry, Event, Format, Inventory, Lift, LiftRules, Mass, Meet,
    PerLift, RankingFormula, Rules, Sex, WeightClasses,
};

/// Returns the attempts of a meet after the given events.
pub fn replay(entries: &[Entry], rules: &Rules, events: &[Event]) -> AttemptTable {
    let mut meet = Meet::new(rules.clone(), entries.to_vec(), inventory());
    for event in events {
        meet.record(event.clone());
    }
    meet.attempts()
}

/// Returns a 25 kg bar, collars included, without plates.
pub const fn inventory() -> Inventory {
    Inventory {
        bar: Bar {
            weight: Mass::from_grams(20_000),
            collars: Mass::from_grams(5_000),
        },
        plates: Vec::new(),
    }
}

/// Returns rules with three attempts per lift, no tie-breaks and no decrease.
pub fn rules(lifts: impl IntoIterator<Item = Lift>) -> Rules {
    let upper_body = LiftRules {
        minimum_opener: Mass::from_grams(0),
        minimum_jump: Mass::from_grams(1_250),
        record_micro_jumps: [250, 500, 750, 1_000].map(Mass::from_grams).to_vec(),
        change_limits: HashMap::new(),
    };
    Rules {
        format: Format::new(lifts).unwrap(),
        attempts_per_lift: NonZeroU8::new(3).unwrap(),
        lifts: PerLift {
            muscle_up: upper_body.clone(),
            pull: upper_body.clone(),
            dip: upper_body,
            squat: LiftRules {
                minimum_opener: Mass::from_grams(25_000),
                minimum_jump: Mass::from_grams(2_500),
                record_micro_jumps: [500, 1_000, 1_500, 2_000].map(Mass::from_grams).to_vec(),
                change_limits: HashMap::new(),
            },
        },
        decrease_allowed: false,
        round_decrease_allowed: false,
        weight_classes: HashMap::from([
            (Sex::F, weight_classes([52, 57, 63, 70])),
            (Sex::M, weight_classes([66, 73, 80, 87, 94, 101])),
        ]),
        divisions: ["Open", "Master"]
            .map(|name| Division {
                name: name.to_owned(),
                age: None,
            })
            .to_vec(),
        upper_tolerance: Mass::from_grams(100),
        lower_tolerance: None,
        appeals_per_athlete: 1,
        no_lift_reasons: HashMap::new(),
        lifting_order_tie_breaks: Vec::new(),
        ranking_formula: RankingFormula::RawTotal,
        ranking_tie_breaks: Vec::new(),
    }
}

fn weight_classes(limits_kg: impl IntoIterator<Item = i32>) -> WeightClasses {
    let limits = limits_kg.into_iter().map(|kg| Mass::from_grams(kg * 1_000));
    WeightClasses::new(limits)
}
