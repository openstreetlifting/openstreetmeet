use osm_domain::{
    Bar, Color, ImpossibleLoad, Mass, Plate, PlateStock, plates_for_bar, plates_for_belt,
};

const BAR: Bar = Bar {
    weight: Mass::from_grams(20_000),
    collars: Mass::from_grams(5_000),
};

fn stock<const N: usize>(plates: [(i32, usize); N]) -> [PlateStock; N] {
    plates.map(|(grams, count)| PlateStock {
        plate: Plate {
            weight: Mass::from_grams(grams),
            color: Color {
                red: 255,
                green: 0,
                blue: 0,
            },
        },
        count,
    })
}

fn load_belt(grams: i32, stock: &[PlateStock]) -> Result<Vec<i32>, ImpossibleLoad> {
    plates_for_belt(Mass::from_grams(grams), stock).map(|plates| weights(&plates))
}

fn load_bar(grams: i32, stock: &[PlateStock]) -> Result<Vec<i32>, ImpossibleLoad> {
    plates_for_bar(Mass::from_grams(grams), BAR, stock).map(|plates| weights(&plates))
}

fn weights(plates: &[Plate]) -> Vec<i32> {
    plates.iter().map(|plate| plate.weight.grams()).collect()
}

const fn impossible(closest: i32) -> ImpossibleLoad {
    ImpossibleLoad {
        closest: Some(Mass::from_grams(closest)),
    }
}

#[test]
fn lists_largest_belt_plates_first() {
    let stock = stock([(1_250, 2), (2_500, 2), (5_000, 2), (10_000, 2), (20_000, 4)]);

    assert_eq!(load_belt(41_250, &stock), Ok(vec![20_000, 20_000, 1_250]));
}

#[test]
fn skips_plate_that_blocks_exact_load() {
    let stock = stock([(25_000, 1), (20_000, 2)]);

    assert_eq!(load_belt(40_000, &stock), Ok(vec![20_000, 20_000]));
}

#[test]
fn needs_no_plates_for_bodyweight() {
    assert_eq!(load_belt(0, &stock([(20_000, 1)])), Ok(Vec::new()));
}

#[test]
fn proposes_closest_lower_load() {
    let stock = stock([(20_000, 4), (10_000, 2), (1_250, 2)]);

    assert_eq!(load_belt(50_250, &stock), Err(impossible(50_000)));
}

#[test]
fn loads_no_more_plates_than_available() {
    let stock = stock([(20_000, 1), (10_000, 1)]);

    assert_eq!(load_belt(40_000, &stock), Err(impossible(30_000)));
}

#[test]
fn lists_plates_for_one_side_of_the_bar() {
    let stock = stock([
        (25_000, 6),
        (20_000, 2),
        (10_000, 2),
        (5_000, 2),
        (2_500, 2),
        (1_250, 2),
    ]);

    assert_eq!(
        load_bar(180_000, &stock),
        Ok(vec![25_000, 25_000, 25_000, 2_500])
    );
}

#[test]
fn needs_no_plates_for_empty_bar() {
    assert_eq!(load_bar(25_000, &stock([(20_000, 2)])), Ok(Vec::new()));
}

#[test]
fn leaves_out_plate_without_a_pair() {
    let stock = stock([(20_000, 3)]);

    assert_eq!(load_bar(105_000, &stock), Err(impossible(65_000)));
}

#[test]
fn refuses_load_that_does_not_split_evenly() {
    let stock = stock([(20_000, 2)]);

    assert_eq!(load_bar(65_001, &stock), Err(impossible(65_000)));
}

#[test]
fn proposes_no_load_below_empty_bar() {
    assert_eq!(
        load_bar(20_000, &stock([(20_000, 2)])),
        Err(ImpossibleLoad { closest: None })
    );
}
