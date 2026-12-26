use osm_domain::{
    Bar, Color, ImpossibleLoad, Inventory, Lift, Mass, Meet, Plate, PlateStock, default_preset,
};

fn inventory<const N: usize>(plates: [(i32, usize); N]) -> Inventory {
    let plates = plates.map(|(grams, count)| PlateStock {
        plate: Plate {
            weight: Mass::from_grams(grams),
            color: Color {
                red: 255,
                green: 0,
                blue: 0,
            },
        },
        count,
    });
    Inventory {
        bar: Bar {
            weight: Mass::from_grams(20_000),
            collars: Mass::from_grams(5_000),
        },
        plates: plates.to_vec(),
    }
}

fn load(inventory: &Inventory, lift: Lift, grams: i32) -> Result<Vec<i32>, ImpossibleLoad> {
    let plates = inventory.plates_for(lift, Mass::from_grams(grams))?;
    Ok(plates.iter().map(|plate| plate.weight.grams()).collect())
}

const fn impossible(closest: i32) -> ImpossibleLoad {
    ImpossibleLoad {
        closest: Some(Mass::from_grams(closest)),
    }
}

#[test]
fn lists_heaviest_belt_plates_first() {
    let inventory = inventory([(1_250, 2), (2_500, 2), (5_000, 2), (10_000, 2), (20_000, 4)]);

    for lift in [Lift::MuscleUp, Lift::Pull, Lift::Dip] {
        assert_eq!(
            load(&inventory, lift, 41_250),
            Ok(vec![20_000, 20_000, 1_250])
        );
    }
}

#[test]
fn skips_plate_that_blocks_exact_load() {
    let inventory = inventory([(25_000, 1), (20_000, 2)]);

    assert_eq!(
        load(&inventory, Lift::Dip, 40_000),
        Ok(vec![20_000, 20_000])
    );
}

#[test]
fn needs_no_plates_for_bodyweight() {
    let inventory = inventory([(20_000, 1)]);

    assert_eq!(load(&inventory, Lift::Pull, 0), Ok(Vec::new()));
}

#[test]
fn proposes_closest_lower_load() {
    let inventory = inventory([(20_000, 4), (10_000, 2), (1_250, 2)]);

    assert_eq!(load(&inventory, Lift::Dip, 50_250), Err(impossible(50_000)));
}

#[test]
fn loads_no_more_plates_than_available() {
    let inventory = inventory([(20_000, 1), (10_000, 1)]);

    assert_eq!(load(&inventory, Lift::Dip, 40_000), Err(impossible(30_000)));
}

#[test]
fn lists_plates_for_one_side_of_the_bar() {
    let inventory = inventory([
        (25_000, 6),
        (20_000, 2),
        (10_000, 2),
        (5_000, 2),
        (2_500, 2),
        (1_250, 2),
    ]);

    assert_eq!(
        load(&inventory, Lift::Squat, 180_000),
        Ok(vec![25_000, 25_000, 25_000, 2_500])
    );
}

#[test]
fn needs_no_plates_for_empty_bar() {
    let inventory = inventory([(20_000, 2)]);

    assert_eq!(load(&inventory, Lift::Squat, 25_000), Ok(Vec::new()));
}

#[test]
fn leaves_out_plate_without_a_pair() {
    let inventory = inventory([(20_000, 3)]);

    assert_eq!(
        load(&inventory, Lift::Squat, 105_000),
        Err(impossible(65_000))
    );
}

#[test]
fn refuses_load_that_does_not_split_evenly() {
    let inventory = inventory([(20_000, 2)]);

    assert_eq!(
        load(&inventory, Lift::Squat, 65_001),
        Err(impossible(65_000))
    );
}

#[test]
fn proposes_no_load_below_empty_bar() {
    let inventory = inventory([(20_000, 2)]);

    assert_eq!(
        load(&inventory, Lift::Squat, 20_000),
        Err(ImpossibleLoad { closest: None })
    );
}

#[test]
fn shows_plate_weights_in_pounds() {
    let inventory = inventory([(20_000, 2)]);
    let meet = Meet::new(default_preset().rules, Vec::new(), inventory);

    let weight = meet.inventory.plates[0].plate.weight;
    assert_eq!(weight, Mass::from_grams(20_000));
    assert_eq!(format!("{:.2}", weight.pounds()), "44.09");
}
