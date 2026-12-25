mod common;

use std::collections::HashMap;
use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::{replay, rules};
use osm_domain::{
    AttemptId, Declaration, Entry, EntryId, Event, EventId, EventKind, Judgment, Lift, Mass,
    RankTieBreak, RankingFormula, RisEdition, Rules, RulesError, Sex, WeightClass, class_places,
    cross_class_places, presets, validate_rules,
};

const FULL_TOTAL: [Lift; 4] = [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat];
const RIS: RankingFormula = RankingFormula::Ris(RisEdition::V2026);

fn athlete(id: u32, sex: Sex, class_kg: i32, bodyweight: Option<i32>) -> Entry {
    Entry {
        id: EntryId(id),
        name: format!("Athlete {id}"),
        sex,
        date_of_birth: NaiveDate::default(),
        weight_class: WeightClass::UpTo(Mass::from_grams(class_kg * 1_000)),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: bodyweight.map(Mass::from_grams),
        flight: None,
    }
}

fn full_total(ranking_formula: RankingFormula) -> Rules {
    Rules {
        ranking_formula,
        ..rules(FULL_TOTAL)
    }
}

/// Records one good attempt per lift, with the whole total on the squat.
fn log(results: &[(Entry, i32)]) -> Vec<Event> {
    let kinds = results.iter().flat_map(|(entry, total)| {
        FULL_TOTAL.into_iter().flat_map(|lift| {
            let attempt = AttemptId {
                entry: entry.id,
                lift,
                number: NonZeroU8::MIN,
            };
            let load = Mass::from_grams(if lift == Lift::Squat { *total } else { 0 });
            [
                EventKind::Declared(Declaration {
                    attempt,
                    load,
                    targets_record: false,
                }),
                EventKind::Judged {
                    attempt,
                    judgment: Judgment::GoodLift,
                },
            ]
        })
    });
    (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform: 1, seq },
            timestamp_ms: 0,
            kind,
        })
        .collect()
}

fn places(results: &[(Entry, i32)], rules: &Rules) -> HashMap<EntryId, usize> {
    let entries: Vec<_> = results.iter().map(|(entry, _)| entry.clone()).collect();
    cross_class_places(&entries, &replay(&entries, rules, &log(results)), rules)
}

#[test]
fn ranks_each_sex_by_total_across_classes() {
    let results = [
        (athlete(1, Sex::M, 73, Some(73_000)), 494_000),
        (athlete(2, Sex::M, 94, Some(93_000)), 570_000),
        (athlete(3, Sex::F, 63, Some(62_300)), 257_500),
    ];

    assert_eq!(
        places(&results, &full_total(RankingFormula::RawTotal)),
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2), (EntryId(3), 1)])
    );
}

#[test]
fn ranks_by_ris() {
    let results = [
        (athlete(1, Sex::M, 94, Some(93_000)), 570_000),
        (athlete(2, Sex::M, 73, Some(73_000)), 494_000),
    ];

    assert_eq!(
        places(&results, &full_total(RIS)),
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2)])
    );
}

#[test]
fn breaks_ties_across_classes() {
    let results = [
        (athlete(1, Sex::M, 80, Some(79_000)), 500_000),
        (athlete(2, Sex::M, 73, Some(72_000)), 500_000),
    ];
    let rules = Rules {
        ranking_tie_breaks: vec![RankTieBreak::Bodyweight],
        ..full_total(RankingFormula::RawTotal)
    };

    assert_eq!(
        places(&results, &rules),
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2)])
    );
}

#[test]
fn breaks_ties_between_equal_ris_scores() {
    let results = [
        (athlete(1, Sex::M, 94, Some(93_010)), 500_000),
        (athlete(2, Sex::M, 94, Some(93_000)), 500_000),
    ];
    let rules = Rules {
        ranking_tie_breaks: vec![RankTieBreak::Bodyweight],
        ..full_total(RIS)
    };

    assert_eq!(
        places(&results, &full_total(RIS)),
        HashMap::from([(EntryId(1), 1), (EntryId(2), 1)])
    );
    assert_eq!(
        places(&results, &rules),
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2)])
    );
}

#[test]
fn leaves_mx_athlete_out_of_ris() {
    let results = [(athlete(1, Sex::Mx, 73, Some(73_000)), 494_000)];
    let entries = [results[0].0.clone()];
    let rules = full_total(RIS);
    let attempts = replay(&entries, &rules, &log(&results));

    assert_eq!(
        cross_class_places(&entries, &attempts, &rules),
        HashMap::new()
    );
    assert_eq!(
        class_places(&entries, &attempts, &rules),
        HashMap::from([(EntryId(1), 1)])
    );
}

#[test]
fn leaves_unweighed_athlete_unranked() {
    let results = [(athlete(1, Sex::M, 73, None), 494_000)];

    for formula in [RankingFormula::RawTotal, RIS] {
        assert_eq!(places(&results, &full_total(formula)), HashMap::new());
    }
}

#[test]
fn refuses_ris_without_all_four_lifts() {
    let results = [(athlete(1, Sex::M, 73, Some(73_000)), 494_000)];
    for lifts in [&[Lift::Squat][..], &[Lift::Pull, Lift::Dip]] {
        let by_total = rules(lifts.iter().copied());
        let by_ris = Rules {
            ranking_formula: RIS,
            ..by_total.clone()
        };

        assert_eq!(validate_rules(&by_total), Ok(()));
        assert_eq!(validate_rules(&by_ris), Err(RulesError::RisNeedsAllLifts));
        assert_eq!(places(&results, &by_ris), HashMap::new());
    }
}

#[test]
fn accepts_rules_of_presets() {
    for preset in presets() {
        assert_eq!(validate_rules(&preset.rules), Ok(()));
    }
}
