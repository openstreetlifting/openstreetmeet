use std::num::NonZeroU8;

/// A competition lift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lift {
    MuscleUp,
    Pull,
    Dip,
    Squat,
}

impl Lift {
    /// All lifts, in competition order.
    pub const ALL: [Self; 4] = [Self::MuscleUp, Self::Pull, Self::Dip, Self::Squat];
}

/// The set of lifts contested at a meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// All four lifts, in competition order.
    FullTotal,
    /// A single lift.
    SingleLift(Lift),
}

impl Format {
    /// Returns the contested lifts, in competition order.
    #[must_use]
    pub fn lifts(self) -> Vec<Lift> {
        match self {
            Self::FullTotal => Lift::ALL.to_vec(),
            Self::SingleLift(lift) => vec![lift],
        }
    }
}

/// The rules of a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The lifts contested at the meet.
    pub format: Format,
    /// The number of attempts each athlete has per lift.
    pub attempts_per_lift: NonZeroU8,
}
