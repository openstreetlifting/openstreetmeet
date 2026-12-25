use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::Hash;

use rust_decimal::Decimal;

use crate::order::compare_missing_last;
use crate::{
    AttemptTable, Entry, EntryId, EventId, Mass, RankTieBreak, RankingFormula, Rules, ris_score,
};

/// Returns the place of every athlete with a total, within their sex, weight
/// class and division.
///
/// Breaks ties with [`Rules::ranking_tie_breaks`]. Athletes who are still tied
/// share a place. Leaves out guests and out-of-class athletes.
#[must_use]
pub fn class_places(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
) -> HashMap<EntryId, usize> {
    places(
        entries,
        attempts,
        rules,
        RankingFormula::RawTotal,
        |entry| (entry.sex, entry.weight_class, &entry.division),
    )
}

/// Returns the place of athletes across weight classes and divisions, within
/// their sex.
///
/// Ranks by [`Rules::ranking_formula`] and breaks ties with
/// [`Rules::ranking_tie_breaks`]. Athletes who are still tied share a place.
///
/// Leaves out guests, out-of-class athletes and athletes without a total. With
/// [`RankingFormula::Ris`], also leaves out athletes who are not weighed yet or
/// compete as [`Sex::Mx`](crate::Sex::Mx). Returns no places if the format does
/// not have all four lifts.
#[must_use]
pub fn cross_class_places(
    entries: &[Entry],
    attempts: &AttemptTable,
    rules: &Rules,
) -> HashMap<EntryId, usize> {
    places(entries, attempts, rules, rules.ranking_formula, |entry| {
        entry.sex
    })
}

fn places<'a, G: Eq + Hash>(
    entries: &'a [Entry],
    attempts: &AttemptTable,
    rules: &Rules,
    formula: RankingFormula,
    group_of: impl Fn(&'a Entry) -> G,
) -> HashMap<EntryId, usize> {
    let mut groups: HashMap<_, Vec<_>> = HashMap::new();
    let ranked = entries
        .iter()
        .filter(|entry| !entry.guest && !entry.is_out_of_class(rules));
    for entry in ranked {
        let score = attempts
            .total(entry.id, &rules.format)
            .and_then(|total| score(entry, total, rules, formula));
        if let Some(score) = score {
            groups.entry(group_of(entry)).or_default().push(Contender {
                entry,
                score,
                total_reached_at: attempts.total_reached_at(entry.id, &rules.format),
            });
        }
    }

    let mut places = HashMap::new();
    for group in groups.values() {
        for &contender in group {
            let ahead = group
                .iter()
                .filter(|&&other| compare(other, contender, &rules.ranking_tie_breaks).is_lt())
                .count();
            places.insert(contender.entry.id, ahead + 1);
        }
    }
    places
}

fn score(entry: &Entry, total: Mass, rules: &Rules, formula: RankingFormula) -> Option<Decimal> {
    match formula {
        RankingFormula::RawTotal => Some(total.grams().into()),
        RankingFormula::Ris(edition) if rules.format.is_full_total() => {
            ris_score(entry.bodyweight?, total, entry.sex, edition)
        }
        RankingFormula::Ris(_) => None,
    }
}

#[derive(Clone, Copy)]
struct Contender<'a> {
    entry: &'a Entry,
    score: Decimal,
    total_reached_at: Option<EventId>,
}

fn compare(a: Contender, b: Contender, tie_breaks: &[RankTieBreak]) -> Ordering {
    b.score
        .cmp(&a.score)
        .then_with(|| break_tie(a, b, tie_breaks))
}

fn break_tie(a: Contender, b: Contender, tie_breaks: &[RankTieBreak]) -> Ordering {
    tie_breaks
        .iter()
        .map(|criterion| match criterion {
            RankTieBreak::Bodyweight => {
                compare_missing_last(a.entry.bodyweight, b.entry.bodyweight)
            }
            RankTieBreak::FirstToReachTotal => {
                compare_same_platform(a.total_reached_at, b.total_reached_at)
            }
        })
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}

fn compare_same_platform(a: Option<EventId>, b: Option<EventId>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) if a.platform == b.platform => a.seq.cmp(&b.seq),
        _ => Ordering::Equal,
    }
}
