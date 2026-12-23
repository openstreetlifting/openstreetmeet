use crate::Mass;

/// Identifies an athlete's entry in a meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryId(pub u32);

/// The sex category an athlete competes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sex {
    M,
    F,
    Mx,
}

/// A bodyweight category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeightClass {
    /// Up to and including a bodyweight, such as -73 kg.
    UpTo(Mass),
    /// Above a bodyweight, such as +101 kg.
    Over(Mass),
}

/// An athlete's entry in a meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: EntryId,
    pub name: String,
    pub sex: Sex,
    pub weight_class: WeightClass,
    pub division: String,
    /// The weigh-in result, or `None` if not weighed yet.
    pub bodyweight: Option<Mass>,
}
