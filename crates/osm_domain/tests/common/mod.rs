use std::collections::HashMap;
use std::num::NonZeroU8;

use osm_domain::{Format, Lift, LiftRules, Mass, PerLift, Rules};

/// Returns rules with three attempts per lift, no tie-breaks and no decrease.
pub fn rules(lifts: impl IntoIterator<Item = Lift>) -> Rules {
    let upper_body = LiftRules {
        minimum_opener: Mass::from_grams(0),
        minimum_jump: Mass::from_grams(1_250),
    };
    Rules {
        format: Format::new(lifts).unwrap(),
        attempts_per_lift: NonZeroU8::new(3).unwrap(),
        lifts: PerLift {
            muscle_up: upper_body,
            pull: upper_body,
            dip: upper_body,
            squat: LiftRules {
                minimum_opener: Mass::from_grams(25_000),
                minimum_jump: Mass::from_grams(2_500),
            },
        },
        decrease_allowed: false,
        no_lift_reasons: HashMap::new(),
        lifting_order_tie_breaks: Vec::new(),
    }
}
