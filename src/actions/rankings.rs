use laravel::{db, str::Uuid};
use num_bigint::BigUint;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(db::FromRow, Serialize)]
pub struct Choice {
    pub id: Uuid,
    name: String,
}

#[derive(db::FromRow)]
pub struct Totals {
    model_id: Uuid,
    condition_id: Uuid,
    acceptable_ms: i64,
    unacceptable_ms: i64,
    to_acceptable: i64,
    to_unacceptable: i64,
}

pub fn matrix(models: Vec<Choice>, conditions: &[Choice], totals: Vec<Totals>) -> Vec<Row> {
    let totals: HashMap<_, _> = totals.into_iter().map(|t| ((t.model_id, t.condition_id), t)).collect();
    let mut rows: Vec<_> = models
        .into_iter()
        .map(|model| {
            let cells = conditions
                .iter()
                .map(|condition| Cell::estimate(totals.get(&(model.id, condition.id))))
                .collect();
            Row { model, cells }
        })
        .collect();
    rank(&mut rows);
    rows
}

#[derive(Serialize)]
pub struct Row {
    model: Choice,
    cells: Vec<Cell>,
}

#[derive(Serialize, Default)]
struct Cell {
    details: Option<Details>,
    reasons: Vec<&'static str>,
    status: Option<&'static str>,
    score: Option<String>,
    precise: Option<String>,
    rank: Option<usize>,
    #[serde(skip)]
    exact: Option<Score>,
}

impl Cell {
    fn estimate(totals: Option<&Totals>) -> Self {
        let Some(t) = totals else {
            return Self {
                status: Some("No evidence"),
                ..Self::default()
            };
        };
        let mut reasons = Vec::new();
        if t.acceptable_ms == 0 {
            reasons.push("No acceptable time");
        }
        if t.unacceptable_ms == 0 {
            reasons.push("No unacceptable time");
        }
        if t.to_acceptable == 0 && t.to_unacceptable == 0 {
            reasons.push("No transitions");
        }
        if !reasons.is_empty() {
            return Self {
                status: Some("Insufficient evidence"),
                details: Some(Details::from(t)),
                reasons,
                ..Self::default()
            };
        }
        let status = (t.to_acceptable == 0 || t.to_unacceptable == 0).then_some("One-direction estimate");
        let score = Score::from_totals(t);
        Self {
            status,
            details: Some(Details::from(t)),
            score: Some(score.percentage(2)),
            precise: Some(format!(
                "{} ({}/{})",
                score.percentage(8),
                score.numerator,
                score.denominator
            )),
            exact: Some(score),
            ..Self::default()
        }
    }
}

struct Score {
    numerator: BigUint,
    denominator: BigUint,
}

impl Score {
    fn from_totals(t: &Totals) -> Self {
        // Clear both rate denominators. Comparing two scores can require 253 bits.
        let recovery = BigUint::from(t.to_acceptable as u64) * t.acceptable_ms as u64;
        let failure = BigUint::from(t.to_unacceptable as u64) * t.unacceptable_ms as u64;
        Self {
            denominator: &recovery + failure,
            numerator: recovery,
        }
    }

    fn compare(&self, other: &Self) -> Ordering {
        (&self.numerator * &other.denominator).cmp(&(&other.numerator * &self.denominator))
    }

    fn percentage(&self, digits: usize) -> String {
        let scale = 10u64.pow(digits as u32);
        let rounded = (&self.numerator * (scale * 100) + &self.denominator / 2u32) / &self.denominator;
        format!("{}.{:0digits$}%", &rounded / scale, rounded % scale)
    }
}

fn rank(rows: &mut [Row]) {
    let mut eligible: Vec<_> = rows
        .iter_mut()
        .flat_map(|row| &mut row.cells)
        .filter_map(|cell| Some((cell.exact.as_ref()?, &mut cell.rank)))
        .collect();
    eligible.sort_unstable_by(|a, b| b.0.compare(a.0));
    let mut previous: Option<&Score> = None;
    let mut rank = 0;
    for (i, (score, result)) in eligible.into_iter().enumerate() {
        if previous.is_none_or(|higher| higher.compare(score) != Ordering::Equal) {
            rank = i + 1;
        }
        *result = Some(rank);
        previous = Some(score);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    acceptable_ms: String,
    unacceptable_ms: String,
    to_acceptable: String,
    to_unacceptable: String,
    failure_rate: Option<String>,
    recovery_rate: Option<String>,
    observed: Option<String>,
}

impl From<&Totals> for Details {
    fn from(t: &Totals) -> Self {
        let total = t.acceptable_ms as u64 + t.unacceptable_ms as u64;
        Self {
            acceptable_ms: t.acceptable_ms.to_string(),
            unacceptable_ms: t.unacceptable_ms.to_string(),
            to_acceptable: t.to_acceptable.to_string(),
            to_unacceptable: t.to_unacceptable.to_string(),
            failure_rate: per_second(t.to_unacceptable, t.acceptable_ms),
            recovery_rate: per_second(t.to_acceptable, t.unacceptable_ms),
            observed: (total > 0).then(|| {
                Score {
                    numerator: BigUint::from(t.acceptable_ms as u64),
                    denominator: BigUint::from(total),
                }
                .percentage(2)
            }),
        }
    }
}

fn per_second(count: i64, milliseconds: i64) -> Option<String> {
    if milliseconds == 0 {
        return None;
    }
    let duration = i128::from(milliseconds);
    let millionths = (i128::from(count) * 1_000_000_000 + duration / 2) / duration;
    if count > 0 && millionths == 0 {
        return Some("<0.000001".into());
    }
    let rate = format!("{}.{:06}", millionths / 1_000_000, millionths % 1_000_000);
    Some(rate.trim_end_matches('0').trim_end_matches('.').into())
}
