mod common;

use std::collections::HashMap;
use std::num::NonZeroU8;

use chrono::NaiveDate;
use common::rules;
use osm_domain::{
    AttemptId, AttemptTable, Declaration, Entry, EntryId, Event, EventId, EventKind, Format,
    Judgment, Lift, Mass, Override, RankTieBreak, Rules, Sex, WeightClass, class_places,
};

const ATHLETE: EntryId = EntryId(1);
const FULL_TOTAL: [Lift; 4] = [Lift::MuscleUp, Lift::Pull, Lift::Dip, Lift::Squat];
const GOOD: Judgment = Judgment::GoodLift;
const NO_LIFT: Judgment = Judgment::NoLift { reason: None };

fn table(attempts: impl IntoIterator<Item = (Lift, u8, i32, Judgment)>) -> AttemptTable {
    let kinds = attempts
        .into_iter()
        .flat_map(|(lift, number, grams, judgment)| {
            let attempt = AttemptId {
                entry: ATHLETE,
                lift,
                number: NonZeroU8::new(number).unwrap(),
            };
            let load = Mass::from_grams(grams);
            [
                EventKind::Declared(Declaration {
                    attempt,
                    load,
                    targets_record: false,
                }),
                EventKind::Judged { attempt, judgment },
            ]
        });
    replay(kinds)
}

fn replay(kinds: impl IntoIterator<Item = EventKind>) -> AttemptTable {
    replay_events(&log(1, kinds))
}

fn replay_events(events: &[Event]) -> AttemptTable {
    common::replay(&[], &rules(FULL_TOTAL), events)
}

fn log(platform: u16, kinds: impl IntoIterator<Item = EventKind>) -> Vec<Event> {
    (1..)
        .zip(kinds)
        .map(|(seq, kind)| Event {
            id: EventId { platform, seq },
            timestamp_ms: i64::from(seq),
            kind,
        })
        .collect()
}

fn men_73(id: u32) -> Entry {
    Entry {
        id: EntryId(id),
        name: format!("Athlete {id}"),
        sex: Sex::M,
        weight_class: WeightClass::UpTo(Mass::from_grams(73_000)),
        date_of_birth: NaiveDate::default(),
        division: "Open".to_owned(),
        guest: false,
        bodyweight: Some(Mass::from_grams(73_000)),
        flight: None,
    }
}

/// Ranks a pull-only meet without tie-breaks.
fn pull_places(results: &[(Entry, i32)]) -> HashMap<EntryId, usize> {
    break_pull_ties(results, &[])
}

/// Ranks a pull-only meet where each entry made one good pull.
fn break_pull_ties(
    results: &[(Entry, i32)],
    tie_breaks: &[RankTieBreak],
) -> HashMap<EntryId, usize> {
    let table = replay(results.iter().flat_map(|(entry, grams)| {
        let attempt = AttemptId {
            entry: entry.id,
            lift: Lift::Pull,
            number: NonZeroU8::MIN,
        };
        let load = Mass::from_grams(*grams);
        [
            EventKind::Declared(Declaration {
                attempt,
                load,
                targets_record: false,
            }),
            EventKind::Judged {
                attempt,
                judgment: GOOD,
            },
        ]
    }));
    let entries: Vec<_> = results.iter().map(|(entry, _)| entry.clone()).collect();
    let rules = Rules {
        ranking_tie_breaks: tie_breaks.to_vec(),
        ..rules([Lift::Pull])
    };
    class_places(&entries, &table, &rules)
}

fn full_total() -> Format {
    Format::new(FULL_TOTAL).unwrap()
}

#[test]
fn sums_best_lifts() {
    let table = table([
        (Lift::MuscleUp, 1, 20_000, GOOD),
        (Lift::Pull, 1, 55_000, GOOD),
        (Lift::Pull, 2, 60_000, GOOD),
        (Lift::Pull, 3, 65_000, NO_LIFT),
        (Lift::Dip, 1, 100_000, GOOD),
        (Lift::Squat, 1, 180_000, GOOD),
    ]);

    let best_pull = table.best_lift(ATHLETE, Lift::Pull);
    assert_eq!(best_pull, Some(Mass::from_grams(60_000)));
    let total = table.total(ATHLETE, &full_total());
    assert_eq!(total, Some(Mass::from_grams(360_000)));
}

#[test]
fn counts_bodyweight_muscle_up() {
    let table = table([
        (Lift::MuscleUp, 1, 0, GOOD),
        (Lift::Pull, 1, 60_000, GOOD),
        (Lift::Dip, 1, 100_000, GOOD),
        (Lift::Squat, 1, 180_000, GOOD),
    ]);

    let best_muscle_up = table.best_lift(ATHLETE, Lift::MuscleUp);
    assert_eq!(best_muscle_up, Some(Mass::from_grams(0)));
    let total = table.total(ATHLETE, &full_total());
    assert_eq!(total, Some(Mass::from_grams(340_000)));
}

#[test]
fn gives_no_total_or_place_after_three_failed_dips() {
    let table = table([
        (Lift::MuscleUp, 1, 20_000, GOOD),
        (Lift::Pull, 1, 60_000, GOOD),
        (Lift::Dip, 1, 100_000, NO_LIFT),
        (Lift::Dip, 2, 100_000, NO_LIFT),
        (Lift::Dip, 3, 100_000, NO_LIFT),
        (Lift::Squat, 1, 180_000, GOOD),
    ]);

    assert_eq!(table.best_lift(ATHLETE, Lift::Dip), None);
    assert_eq!(table.total(ATHLETE, &full_total()), None);
    let places = class_places(&[men_73(1)], &table, &rules(FULL_TOTAL));
    assert_eq!(places.get(&ATHLETE), None);
}

#[test]
fn totals_single_lift_format() {
    let table = table([(Lift::Pull, 1, 50_000, GOOD), (Lift::Pull, 2, 60_000, GOOD)]);

    let format = Format::new([Lift::Pull]).unwrap();
    let total = table.total(ATHLETE, &format);
    assert_eq!(total, Some(Mass::from_grams(60_000)));
}

#[test]
fn totals_partial_format() {
    let table = table([(Lift::Pull, 1, 60_000, GOOD), (Lift::Dip, 1, 100_000, GOOD)]);

    let format = Format::new([Lift::Pull, Lift::Dip]).unwrap();
    let total = table.total(ATHLETE, &format);
    assert_eq!(total, Some(Mass::from_grams(160_000)));
}

#[test]
fn ranks_class_by_descending_total() {
    let places = pull_places(&[
        (men_73(1), 425_000),
        (men_73(2), 358_750),
        (men_73(3), 433_750),
    ]);

    assert_eq!(
        places,
        HashMap::from([(EntryId(3), 1), (EntryId(1), 2), (EntryId(2), 3)])
    );
}

#[test]
fn categories_are_ranked_apart() {
    let woman = Entry {
        sex: Sex::F,
        ..men_73(2)
    };
    let heavier = Entry {
        weight_class: WeightClass::Over(Mass::from_grams(101_000)),
        ..men_73(3)
    };
    let master = Entry {
        division: "Master".to_owned(),
        ..men_73(4)
    };
    let places = pull_places(&[
        (men_73(1), 60_000),
        (woman, 50_000),
        (heavier, 80_000),
        (master, 55_000),
    ]);

    assert_eq!(places, (1..=4).map(|id| (EntryId(id), 1)).collect());
}

fn weighed(id: u32, grams: i32) -> Entry {
    Entry {
        bodyweight: Some(Mass::from_grams(grams)),
        ..men_73(id)
    }
}

#[test]
fn shares_place_without_tie_breaks() {
    let places = pull_places(&[
        (weighed(1, 72_400), 60_000),
        (weighed(2, 72_900), 60_000),
        (weighed(3, 71_000), 50_000),
    ]);

    assert_eq!(
        places,
        HashMap::from([(EntryId(1), 1), (EntryId(2), 1), (EntryId(3), 3)])
    );
}

#[test]
fn ranks_lighter_athlete_first_at_equal_totals() {
    let results = [
        (weighed(1, 72_900), 60_000),
        (weighed(2, 72_400), 60_000),
        (weighed(3, 71_000), 50_000),
    ];
    let places = break_pull_ties(&results, &[RankTieBreak::Bodyweight]);

    assert_eq!(
        places,
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2), (EntryId(3), 3)])
    );
}

#[test]
fn shares_place_at_equal_totals_and_bodyweights() {
    let results = [(weighed(1, 72_400), 60_000), (weighed(2, 72_400), 60_000)];
    let places = break_pull_ties(&results, &[RankTieBreak::Bodyweight]);

    assert_eq!(places, HashMap::from([(EntryId(1), 1), (EntryId(2), 1)]));
}

#[test]
fn leaves_guest_unranked() {
    let guest = Entry {
        guest: true,
        ..men_73(1)
    };
    let places = pull_places(&[(guest, 60_000), (men_73(2), 55_000)]);

    assert_eq!(places, HashMap::from([(EntryId(2), 1)]));
}

#[test]
fn leaves_out_of_class_athlete_unranked() {
    let too_heavy = Entry {
        bodyweight: Some(Mass::from_grams(73_200)),
        ..men_73(1)
    };
    let places = pull_places(&[(too_heavy, 60_000), (men_73(2), 55_000)]);

    assert_eq!(places, HashMap::from([(EntryId(2), 1)]));
}

#[test]
fn leaves_unweighed_athlete_unranked() {
    let unweighed = Entry {
        bodyweight: None,
        ..men_73(1)
    };
    let places = pull_places(&[(unweighed, 60_000), (men_73(2), 55_000)]);

    assert_eq!(places, HashMap::from([(EntryId(2), 1)]));
}

#[test]
fn ranks_athlete_weighed_late() {
    let mut late = Entry {
        bodyweight: None,
        ..men_73(1)
    };
    late.bodyweight = Some(Mass::from_grams(72_400));
    let places = pull_places(&[(late, 60_000), (men_73(2), 55_000)]);

    assert_eq!(places, HashMap::from([(EntryId(1), 1), (EntryId(2), 2)]));
}

const fn good_lift(entry: u32, lift: Lift, number: u8, grams: i32) -> [EventKind; 2] {
    let attempt = AttemptId {
        entry: EntryId(entry),
        lift,
        number: NonZeroU8::new(number).unwrap(),
    };
    [
        EventKind::Declared(Declaration {
            attempt,
            load: Mass::from_grams(grams),
            targets_record: false,
        }),
        EventKind::Judged {
            attempt,
            judgment: GOOD,
        },
    ]
}

/// Ranks athletes 1 and 2, who weigh the same.
fn rank_by_first_to_reach<const N: usize>(
    lifts: [Lift; N],
    attempts: &AttemptTable,
) -> HashMap<EntryId, usize> {
    let rules = Rules {
        ranking_tie_breaks: vec![RankTieBreak::Bodyweight, RankTieBreak::FirstToReachTotal],
        ..rules(lifts)
    };
    class_places(&[weighed(1, 72_400), weighed(2, 72_400)], attempts, &rules)
}

#[test]
fn ranks_first_athlete_to_reach_total_first() {
    let attempts = replay(
        [
            good_lift(1, Lift::Pull, 1, 60_000),
            good_lift(2, Lift::Pull, 1, 60_000),
            good_lift(2, Lift::Dip, 1, 100_000),
            good_lift(1, Lift::Dip, 1, 100_000),
        ]
        .concat(),
    );

    assert_eq!(
        rank_by_first_to_reach([Lift::Pull, Lift::Dip], &attempts),
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2)])
    );
}

#[test]
fn ignores_later_attempts_that_do_not_raise_total() {
    let attempts = replay(
        [
            good_lift(1, Lift::Pull, 1, 60_000),
            good_lift(2, Lift::Pull, 1, 60_000),
            good_lift(1, Lift::Pull, 2, 60_000),
        ]
        .concat(),
    );

    assert_eq!(
        rank_by_first_to_reach([Lift::Pull], &attempts),
        HashMap::from([(EntryId(1), 1), (EntryId(2), 2)])
    );
}

#[test]
fn keeps_moment_total_was_reached_after_correction() {
    let mut kinds = [
        good_lift(1, Lift::Pull, 1, 60_000),
        good_lift(2, Lift::Pull, 1, 60_000),
    ]
    .concat();
    for judgment in [NO_LIFT, GOOD] {
        kinds.push(EventKind::JudgmentCorrected {
            attempt: AttemptId {
                entry: EntryId(1),
                lift: Lift::Pull,
                number: NonZeroU8::MIN,
            },
            judgment,
        });
    }

    assert_eq!(
        rank_by_first_to_reach([Lift::Pull], &replay(kinds)),
        HashMap::from([(EntryId(1), 1), (EntryId(2), 2)])
    );
}

#[test]
fn shares_place_across_platforms() {
    let events = [
        log(1, good_lift(1, Lift::Pull, 1, 60_000)),
        log(2, good_lift(2, Lift::Pull, 1, 60_000)),
    ]
    .concat();

    assert_eq!(
        rank_by_first_to_reach([Lift::Pull], &replay_events(&events)),
        HashMap::from([(EntryId(1), 1), (EntryId(2), 1)])
    );
}

#[test]
fn dates_total_from_retake() {
    let mut kinds = [
        good_lift(1, Lift::Pull, 1, 60_000),
        good_lift(2, Lift::Pull, 1, 60_000),
    ]
    .concat();
    let attempt = AttemptId {
        entry: EntryId(1),
        lift: Lift::Pull,
        number: NonZeroU8::MIN,
    };
    kinds.push(EventKind::RetakeGranted {
        attempt,
        decision: Override::new("Martin", "Belt loaded with 55 kg").unwrap(),
    });
    kinds.push(EventKind::Judged {
        attempt,
        judgment: GOOD,
    });

    assert_eq!(
        rank_by_first_to_reach([Lift::Pull], &replay(kinds)),
        HashMap::from([(EntryId(2), 1), (EntryId(1), 2)])
    );
}
