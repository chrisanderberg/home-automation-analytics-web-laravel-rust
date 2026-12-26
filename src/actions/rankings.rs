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

#[derive(Serialize)]
pub struct Row {
    model: Choice,
    cells: Vec<Cell>,
}

#[derive(Serialize)]
pub struct Exclusion {
    model: Choice,
    condition: Choice,
    baseline: Cell,
    alternative: Cell,
}

#[derive(Serialize)]
pub struct Comparison {
    model: Choice,
    condition: Choice,
    baseline: Cell,
    alternative: Cell,
    change: String,
    movement: isize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovementSummary {
    climbs: usize,
    falls: usize,
    unchanged: usize,
    largest_climb: Option<isize>,
    largest_fall: Option<isize>,
    leaders_changed: bool,
}

pub fn movement_summary(rows: &[Comparison]) -> Option<MovementSummary> {
    if rows.is_empty() {
        return None;
    }
    let climbs = rows.iter().filter(|row| row.movement > 0).count();
    let falls = rows.iter().filter(|row| row.movement < 0).count();
    Some(MovementSummary {
        climbs,
        falls,
        unchanged: rows.len() - climbs - falls,
        largest_climb: rows.iter().map(|row| row.movement).max().filter(|&n| n > 0),
        largest_fall: rows.iter().map(|row| row.movement).min().filter(|&n| n < 0),
        leaders_changed: rows
            .iter()
            .any(|row| (row.baseline.rank == Some(1)) != (row.alternative.rank == Some(1))),
    })
}

pub fn matrix(models: Vec<Choice>, conditions: &[Choice], totals: Vec<Totals>) -> Vec<Row> {
    let totals = by_pair(totals);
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
    rank(rows.iter_mut().flat_map(|row| &mut row.cells));
    rows
}

pub fn compare(
    models: &[Choice],
    conditions: &[Choice],
    baseline: Vec<Totals>,
    alternative: Vec<Totals>,
) -> (Vec<Comparison>, Vec<Exclusion>) {
    let baseline = by_pair(baseline);
    let alternative = by_pair(alternative);
    let mut rows = Vec::new();
    let mut exclusions = Vec::new();
    for model in models {
        for condition in conditions {
            let pair = (model.id, condition.id);
            let baseline = Cell::estimate(baseline.get(&pair));
            let alternative = Cell::estimate(alternative.get(&pair));
            let (Some(before), Some(after)) = (&baseline.exact, &alternative.exact) else {
                exclusions.push(Exclusion {
                    model: model.clone(),
                    condition: condition.clone(),
                    baseline,
                    alternative,
                });
                continue;
            };
            rows.push(Comparison {
                model: model.clone(),
                condition: condition.clone(),
                change: after.change_from(before),
                baseline,
                alternative,
                movement: 0,
            });
        }
    }
    rank(rows.iter_mut().map(|row| &mut row.baseline));
    rank(rows.iter_mut().map(|row| &mut row.alternative));
    for row in &mut rows {
        row.movement = row.baseline.rank.unwrap() as isize - row.alternative.rank.unwrap() as isize;
    }
    (rows, exclusions)
}

pub async fn population_options(id: Uuid) -> laravel::Result<(Vec<Choice>, Vec<Choice>)> {
    let models = db::query!("SELECT id, name, archived FROM strategy_models WHERE control_id = {id} ORDER BY name_key")
        .select_as::<Choice>()
        .await?;
    let conditions = db::query!("SELECT id, name, archived FROM conditions WHERE control_id = {id} ORDER BY name_key")
        .select_as::<Choice>()
        .await?;
    Ok((models, conditions))
}

pub fn selected(options: &[Choice], filter: Option<&str>) -> Vec<Choice> {
    let Some(filter) = filter else {
        return options.iter().filter(|choice| !choice.archived).cloned().collect();
    };
    let ids: std::collections::HashSet<_> = filter.split(',').collect();
    options
        .iter()
        .filter(|choice| ids.contains(choice.id.to_string().as_str()))
        .cloned()
        .collect()
}

pub async fn evaluation_variants(id: Uuid) -> laravel::Result<Vec<Choice>> {
    db::query!("SELECT id, name, archived FROM evaluation_variants WHERE control_id = {id} ORDER BY name_key")
        .select_as::<Choice>()
        .await
}

pub fn selected_variant(variants: &[Choice], requested: Option<&str>, exclude: Option<Uuid>) -> Option<Uuid> {
    variants
        .iter()
        .find(|v| {
            Some(v.id) != exclude
                && match requested {
                    Some(id) => v.id.to_string() == id,
                    None => !v.archived,
                }
        })
        .map(|v| v.id)
}

pub async fn totals(id: Uuid, variant: Uuid) -> laravel::Result<Vec<Totals>> {
    db::query!(
        "SELECT model_id, condition_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable
         FROM combination_totals WHERE control_id = {id} AND variant_id = {variant} AND has_evidence"
    )
    .select_as::<Totals>()
    .await
}

fn by_pair(totals: Vec<Totals>) -> HashMap<(Uuid, Uuid), Totals> {
    totals.into_iter().map(|t| ((t.model_id, t.condition_id), t)).collect()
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
        format!("{}%", self.points(digits))
    }

    fn points(&self, digits: usize) -> String {
        let scale = 10u64.pow(digits as u32);
        let rounded = (&self.numerator * (scale * 100) + &self.denominator / 2u32) / &self.denominator;
        format!("{}.{:0digits$}", &rounded / scale, rounded % scale)
    }

    fn change_from(&self, baseline: &Self) -> String {
        let a = &self.numerator * &baseline.denominator;
        let b = &baseline.numerator * &self.denominator;
        let (sign, numerator) = match a.cmp(&b) {
            Ordering::Greater => ("+", a - b),
            Ordering::Less => ("-", b - a),
            Ordering::Equal => return "0.00".into(),
        };
        let difference = Score {
            numerator,
            denominator: &self.denominator * &baseline.denominator,
        };
        format!("{sign}{}", difference.points(2))
    }
}

fn rank<'a>(cells: impl Iterator<Item = &'a mut Cell>) {
    let mut eligible: Vec<_> = cells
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
