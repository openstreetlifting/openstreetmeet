use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use thiserror::Error;

use crate::Mass;

/// A weight plate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate {
    pub weight: Mass,
    pub color: Color,
}

/// How many of a plate the meet has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlateStock {
    pub plate: Plate,
    pub count: usize,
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

/// Returns the plates that make up `load`, sorted from heaviest to lightest.
///
/// # Errors
///
/// Returns [`ImpossibleLoad`] if the stock cannot make exactly `load`.
pub fn plates_for_belt(load: Mass, stock: &[PlateStock]) -> Result<Vec<Plate>, ImpossibleLoad> {
    let mut lightest_first: Vec<_> = stock.iter().collect();
    lightest_first.sort_by_key(|stock| stock.plate.weight);

    let mut loads: BTreeSet<_> = iter::once(Mass::from_grams(0))
        .filter(|&empty| empty <= load)
        .collect();
    let mut steps = Vec::new();
    for stock in lightest_first {
        let counts = max_count_by_load(stock, &loads, load);
        loads = counts.keys().copied().collect();
        steps.push((stock.plate, counts));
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

/// Returns every load up to `maximum` that `stock` can make on top of `loads`,
/// with the most plates of `stock` it can use.
fn max_count_by_load(
    stock: &PlateStock,
    loads: &BTreeSet<Mass>,
    maximum: Mass,
) -> BTreeMap<Mass, usize> {
    let mut counts = BTreeMap::new();
    for &load in loads {
        let heavier = iter::successors(Some(load), |&load| Some(load + stock.plate.weight));
        for (load, count) in heavier
            .take_while(|&load| load <= maximum)
            .zip(0..=stock.count)
        {
            let most = counts.entry(load).or_insert(count);
            *most = count.max(*most);
        }
    }
    counts
}
