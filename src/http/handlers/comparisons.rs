use crate::actions::rankings::{self, Choice};
use crate::models::Control;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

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
        let variants = rankings::evaluation_variants(id).await?;
        let baseline = select(&variants, selection.baseline.as_deref(), None);
        let alternative = select(&variants, selection.alternative.as_deref(), baseline);
        let data = if let (Some(left), Some(right)) = (baseline, alternative) {
            let models = db::query!(
                "SELECT id, name, archived FROM strategy_models WHERE control_id = {id} AND NOT archived ORDER BY name_key"
            )
            .select_as::<Choice>()
            .await?;
            let conditions = db::query!(
                "SELECT id, name, archived FROM conditions WHERE control_id = {id} AND NOT archived ORDER BY name_key"
            )
            .select_as::<Choice>()
            .await?;
            Some((models, conditions, rankings::totals(id, left).await?, rankings::totals(id, right).await?))
        } else {
            None
        };
        Ok((control, variants, baseline, alternative, data))
    })
    .await?;
    let control = json!({"id":id,"name":control.name,"archived":control.archived});
    let (rows, exclusions) = data
        .map(|(models, conditions, left, right)| rankings::compare(&models, &conditions, left, right))
        .unwrap_or_default();
    let summary = rankings::movement_summary(&rows);
    Ok(inertia::render(
        "Controls/Compare",
        props! {control, variants, baseline, alternative, rows, exclusions, summary},
    ))
}

fn select(variants: &[Choice], requested: Option<&str>, exclude: Option<Uuid>) -> Option<Uuid> {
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
