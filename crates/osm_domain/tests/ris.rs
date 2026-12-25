use osm_domain::{Mass, RisEdition, Sex, ris_score};
use rust_decimal::Decimal;

#[test]
fn matches_published_worlds_2023_scores() {
    let published = [
        (Sex::M, 91_700, 586_500, "113.43"),
        (Sex::M, 85_600, 557_250, "110.79"),
        (Sex::M, 66_000, 442_750, "108.08"),
        (Sex::M, 113_200, 562_500, "105.34"),
        (Sex::F, 62_300, 257_500, "108.28"),
        (Sex::F, 53_700, 230_500, "105.08"),
        (Sex::F, 67_600, 260_000, "108.05"),
    ];

    for (sex, bodyweight, total, score) in published {
        let computed = ris_score(
            Mass::from_grams(bodyweight),
            Mass::from_grams(total),
            sex,
            RisEdition::V2024,
        );
        assert_eq!(
            computed.map(|computed| computed.to_string()).as_deref(),
            Some(score)
        );
    }
}

#[test]
fn scores_with_2026_constants() {
    let score = ris_score(
        Mass::from_grams(73_000),
        Mass::from_grams(494_000),
        Sex::M,
        RisEdition::V2026,
    );

    assert_eq!(score, Some(Decimal::new(10_670, 2)));
}

#[test]
fn gives_no_score_to_mx_athlete() {
    let score = ris_score(
        Mass::from_grams(73_000),
        Mass::from_grams(494_000),
        Sex::Mx,
        RisEdition::CURRENT,
    );

    assert_eq!(score, None);
}
