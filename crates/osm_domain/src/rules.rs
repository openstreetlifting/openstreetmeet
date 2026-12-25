use std::collections::HashMap;
use std::num::NonZeroU8;
use std::ops::Index;

use crate::{Division, Mass, RisEdition, Sex, WeightClasses};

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
    /// Sorts the lifts in competition order and removes duplicates.
    #[must_use]
    pub fn new(lifts: impl IntoIterator<Item = Lift>) -> Option<Self> {
        let mut lifts: Vec<_> = lifts.into_iter().collect();
        lifts.sort_unstable();
        lifts.dedup();
        (!lifts.is_empty()).then_some(Self(lifts))
    }

    /// Creates the format with all four lifts.
    #[must_use]
    pub fn full_total() -> Self {
        Self(vec![Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat])
    }

    pub(crate) fn is_full_total(&self) -> bool {
        *self == Self::full_total()
    }

    /// Returns the contested lifts, in competition order.
    #[must_use]
    pub fn lifts(&self) -> &[Lift] {
        &self.0
    }
}

/// A criterion that separates athletes who declared the same load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderTieBreak {
    /// The lighter athlete lifts first.
    Bodyweight,
    /// Athletes keep their order from the previous round.
    PreviousOrder,
}

/// How to compare athletes of different weight classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RankingFormula {
    /// The heaviest total places first.
    RawTotal,
    /// The highest [RIS score](crate::ris_score) places first.
    ///
    /// Use it only for a format with all four lifts.
    Ris(RisEdition),
}

/// A criterion that separates athletes with equal totals or scores in the
/// ranking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankTieBreak {
    /// The lighter athlete places first.
    Bodyweight,
    /// The first athlete to reach the total places first. Athletes on different
    /// platforms stay tied.
    FirstToReachTotal,
}

/// A value for each competition lift, indexed by [`Lift`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerLift<T> {
    pub muscle_up: T,
    pub pull: T,
    pub dip: T,
    pub squat: T,
}

impl<T> Index<Lift> for PerLift<T> {
    type Output = T;

    fn index(&self, lift: Lift) -> &T {
        match lift {
            Lift::MuscleUp => &self.muscle_up,
            Lift::Pull => &self.pull,
            Lift::Dip => &self.dip,
            Lift::Squat => &self.squat,
        }
    }
}

/// The loads allowed in a lift.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftRules {
    /// The lightest load an athlete may declare.
    pub minimum_opener: Mass,
    /// The smallest increase from one attempt to the next.
    pub minimum_jump: Mass,
    /// The smaller increases allowed for a record attempt.
    pub record_micro_jumps: Vec<Mass>,
    /// How many times an athlete may change an attempt, by attempt number.
    ///
    /// Athletes may change any other attempt freely.
    pub change_limits: HashMap<NonZeroU8, usize>,
}

/// The rules of a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The lifts contested at the meet.
    pub format: Format,
    /// The number of attempts each athlete has per lift.
    pub attempts_per_lift: NonZeroU8,
    /// The loads allowed in each lift.
    pub lifts: PerLift<LiftRules>,
    /// Whether an athlete may declare less than their previous attempt.
    pub decrease_allowed: bool,
    /// Whether an athlete may declare less than a load already lifted in the round.
    pub round_decrease_allowed: bool,
    /// The weight classes of each sex.
    pub weight_classes: HashMap<Sex, WeightClasses>,
    /// The divisions athletes can enter.
    pub divisions: Vec<Division>,
    /// How far above the upper limit of their class an athlete may weigh.
    pub upper_tolerance: Mass,
    /// How far below the lower limit of their class an athlete may weigh.
    ///
    /// Set it to `None` to accept any lower bodyweight.
    pub lower_tolerance: Option<Mass>,
    /// The number of appeals each athlete has for the meet.
    ///
    /// An athlete loses an appeal only when the jury rejects it.
    pub appeals_per_athlete: usize,
    /// The reasons the table can choose for a no lift, per lift.
    pub no_lift_reasons: HashMap<Lift, Vec<String>>,
    /// The criteria that break ties in the lifting order, most important first.
    pub lifting_order_tie_breaks: Vec<OrderTieBreak>,
    /// The formula that ranks athletes across weight classes.
    pub ranking_formula: RankingFormula,
    /// The criteria that break ties in the ranking, most important first.
    pub ranking_tie_breaks: Vec<RankTieBreak>,
}
