use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use thiserror::Error;

use crate::Mass;

/// Plates of the same weight available at the meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate {
    /// The weight of one plate.
    pub weight: Mass,
    /// How many of these plates the meet has.
    pub count: usize,
    pub color: Color,
}

/// An RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// An error returned when the plates cannot make a load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the plates cannot make this load")]
pub struct ImpossibleLoad {
    /// The closest lower load the plates can make, if any.
    pub closest: Option<Mass>,
}

/// Returns the plates to hang on the belt for a muscle-up, pull or dip, largest
/// first.
///
/// A plate appears once for each time it is loaded.
///
/// # Errors
///
/// Returns [`ImpossibleLoad`] if the plates cannot make exactly `load`.
pub fn belt_plates(load: Mass, plates: &[Plate]) -> Result<Vec<&Plate>, ImpossibleLoad> {
    let mut lightest_first: Vec<_> = plates.iter().collect();
    lightest_first.sort_by_key(|plate| plate.weight);

    let mut loads: BTreeSet<_> = iter::once(Mass::from_grams(0))
        .filter(|&empty| empty <= load)
        .collect();
    let mut steps = Vec::new();
    for plate in lightest_first {
        let counts = most_plates_per_load(plate, &loads, load);
        loads = counts.keys().copied().collect();
        steps.push((plate, counts));
    }

    let closest = loads.last().copied();
    if closest != Some(load) {
        return Err(ImpossibleLoad { closest });
    }

    let mut remaining = load;
    let mut loaded = Vec::new();
    for (plate, counts) in steps.into_iter().rev() {
        for _ in 0..counts[&remaining] {
            loaded.push(plate);
            remaining = remaining - plate.weight;
        }
    }
    Ok(loaded)
}

fn most_plates_per_load(
    plate: &Plate,
    loads: &BTreeSet<Mass>,
    maximum: Mass,
) -> BTreeMap<Mass, usize> {
    let mut counts = BTreeMap::new();
    for &load in loads {
        let heavier = iter::successors(Some(load), |&load| Some(load + plate.weight));
        for (load, count) in heavier
            .take_while(|&load| load <= maximum)
            .zip(0..=plate.count)
        {
            let most = counts.entry(load).or_insert(count);
            *most = count.max(*most);
        }
    }
    counts
}
