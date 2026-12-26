use crate::actions::rankings;
use crate::models::Control;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

#[laravel::query]
pub struct Selection {
    variant: Option<String>,
    models: Option<String>,
    conditions: Option<String>,
}

pub async fn index(control: Control, Query(selection): Query<Selection>) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Rankings · Home Automation Analytics"));
    let id = control.id;
    let (control, models, conditions, variants, variant_id, totals) = db::transaction(async |_| {
        let control = Control::find_or_fail(id).await?;
        let (models, conditions) = rankings::population_options(id).await?;
        let variants = rankings::evaluation_variants(id).await?;
        let variant_id = rankings::selected_variant(&variants, selection.variant.as_deref(), None);
        let totals = if let Some(variant) = variant_id {
            rankings::totals(id, variant).await?
        } else {
            Vec::new()
        };
        Ok((control, models, conditions, variants, variant_id, totals))
    })
    .await?;
    let control = json!({"id":id,"name":control.name,"archived":control.archived});
    let model_options = models;
    let condition_options = conditions;
    let models = rankings::selected(&model_options, selection.models.as_deref());
    let conditions = rankings::selected(&condition_options, selection.conditions.as_deref());
    let model_ids: Vec<_> = models.iter().map(|model| model.id).collect();
    let rows = if variant_id.is_some() && !conditions.is_empty() {
        rankings::matrix(models, &conditions, totals)
    } else {
        Vec::new()
    };
    Ok(inertia::render(
        "Controls/Rankings",
        props! {generatedAt => laravel::now().timestamp().as_millisecond(), control, conditions, variants, variantId => variant_id, rows,
        modelOptions => model_options, conditionOptions => condition_options, modelIds => model_ids},
    ))
}
