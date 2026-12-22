use std::collections::HashMap;
use std::num::NonZeroU8;

/// A competition lift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lift {
    MuscleUp,
    Pull,
    Dip,
    Squat,
}

/// The lifts contested at a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format(Vec<Lift>);

impl Format {
    /// Creates a format from the given lifts, or returns `None` if there are none.
    ///
    /// Lifts are sorted in competition order and duplicates are removed.
    #[must_use]
    pub fn new(lifts: impl IntoIterator<Item = Lift>) -> Option<Self> {
        let mut lifts: Vec<_> = lifts.into_iter().collect();
        lifts.sort_unstable();
        lifts.dedup();
        (!lifts.is_empty()).then_some(Self(lifts))
    }

    /// Returns the contested lifts, in competition order.
    #[must_use]
    pub fn lifts(&self) -> &[Lift] {
        &self.0
    }
}

/// The rules of a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The lifts contested at the meet.
    pub format: Format,
    /// The number of attempts each athlete has per lift.
    pub attempts_per_lift: NonZeroU8,
    /// The reasons offered for a no lift, per lift.
    pub no_lift_reasons: HashMap<Lift, Vec<String>>,
}
