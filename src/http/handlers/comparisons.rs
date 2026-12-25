use crate::actions::rankings::{self, Choice, Totals};
use crate::models::Control;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::json;

#[derive(db::FromRow, Serialize)]
struct Variant {
    id: Uuid,
    name: String,
    archived: bool,
}

#[laravel::query]
pub struct Selection {
    baseline: Option<String>,
    alternative: Option<String>,
}

pub async fn index(control: Control, Query(selection): Query<Selection>) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Compare · Home Automation Analytics"));
    let id = control.id;
    let (control, variants, baseline, alternative, data) = db::transaction(async |_| {
        let control = Control::find_or_fail(id).await?;
        let variants =
            db::query!("SELECT id, name, archived FROM evaluation_variants WHERE control_id = {id} ORDER BY name_key")
                .select_as::<Variant>()
                .await?;
        let baseline = select(&variants, selection.baseline.as_deref(), None);
        let alternative = select(&variants, selection.alternative.as_deref(), baseline);
        let data = if let (Some(left), Some(right)) = (baseline, alternative) {
            let models = db::query!(
                "SELECT id, name FROM strategy_models WHERE control_id = {id} AND NOT archived ORDER BY name_key"
            )
            .select_as::<Choice>()
            .await?;
            let conditions = db::query!(
                "SELECT id, name FROM conditions WHERE control_id = {id} AND NOT archived ORDER BY name_key"
            )
            .select_as::<Choice>()
            .await?;
            Some((models, conditions, totals(id, left).await?, totals(id, right).await?))
        } else {
            None
        };
        Ok((control, variants, baseline, alternative, data))
    })
    .await?;
    let control = json!({"id":id,"name":control.name,"archived":control.archived});
    let rows = data
        .map(|(models, conditions, left, right)| rankings::compare(&models, &conditions, left, right))
        .unwrap_or_default();
    let summary = rankings::movement_summary(&rows);
    Ok(inertia::render(
        "Controls/Compare",
        props! {control, variants, baseline, alternative, rows, summary},
    ))
}

fn select(variants: &[Variant], requested: Option<&str>, exclude: Option<Uuid>) -> Option<Uuid> {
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

async fn totals(id: Uuid, variant: Uuid) -> laravel::Result<Vec<Totals>> {
    db::query!(
        "SELECT model_id, condition_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable
         FROM combination_totals WHERE control_id = {id} AND variant_id = {variant} AND has_evidence"
    )
    .select_as::<Totals>()
    .await
}
