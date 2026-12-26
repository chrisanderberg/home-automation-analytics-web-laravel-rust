use crate::actions::rankings;
use crate::models::Control;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

#[laravel::query]
pub struct Selection {
    models: Option<String>,
    conditions: Option<String>,
    baseline: Option<String>,
    alternative: Option<String>,
}

pub async fn index(control: Control, Query(selection): Query<Selection>) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Compare · Home Automation Analytics"));
    let id = control.id;
    let (control, variants, baseline, alternative, options, data) = db::transaction(async |_| {
        let control = Control::find_or_fail(id).await?;
        let variants = rankings::evaluation_variants(id).await?;
        let reserved = if selection.baseline.is_none() && selection.alternative.is_some() {
            rankings::selected_variant(&variants, selection.alternative.as_deref(), None)
        } else {
            None
        };
        let baseline = rankings::selected_variant(&variants, selection.baseline.as_deref(), reserved);
        let alternative = rankings::selected_variant(&variants, selection.alternative.as_deref(), baseline);
        let options = rankings::population_options(id).await?;
        let data = if let (Some(left), Some(right)) = (baseline, alternative) {
            Some((rankings::totals(id, left).await?, rankings::totals(id, right).await?))
        } else {
            None
        };
        Ok((control, variants, baseline, alternative, options, data))
    })
    .await?;
    let control = json!({"id":id,"name":control.name,"archived":control.archived});
    let (model_options, condition_options) = options;
    let models = rankings::selected(&model_options, selection.models.as_deref());
    let conditions = rankings::selected(&condition_options, selection.conditions.as_deref());
    let model_ids: Vec<_> = models.iter().map(|m| m.id).collect();
    let condition_ids: Vec<_> = conditions.iter().map(|c| c.id).collect();
    let (rows, exclusions) = data
        .map(|(left, right)| rankings::compare(&models, &conditions, left, right))
        .unwrap_or_default();
    let summary = rankings::movement_summary(&rows);
    Ok(inertia::render(
        "Controls/Compare",
        props! {generatedAt => laravel::now().timestamp().as_millisecond(), control, variants, baseline, alternative, rows, exclusions, summary,
        modelOptions => model_options, conditionOptions => condition_options, modelIds => model_ids, conditionIds => condition_ids},
    ))
}
