use laravel::{db, str::Uuid};
use num_bigint::BigUint;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Clone, db::FromRow, Serialize)]
pub struct Choice {
    pub id: Uuid,
    name: String,
    pub archived: bool,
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
    reasons: Vec<&'static str>,
    status: Option<&'static str>,
    score: Option<String>,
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
                reasons,
                ..Self::default()
            };
        }
        let status = (t.to_acceptable == 0 || t.to_unacceptable == 0).then_some("One-direction estimate");
        let score = Score::from_totals(t);
        Self {
            status,
            score: Some(score.percentage()),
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

    fn percentage(&self) -> String {
        let hundredths = (&self.numerator * 10000u32 + &self.denominator / 2u32) / &self.denominator;
        format!("{}.{:02}%", &hundredths / 100u32, hundredths % 100u32)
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
