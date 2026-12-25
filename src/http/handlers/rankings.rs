use crate::actions::rankings::{self, Choice, Totals};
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

fn selected(options: &[Choice], filter: Option<&str>) -> Vec<Choice> {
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

pub async fn index(control: Control, Query(selection): Query<Selection>) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Rankings · Home Automation Analytics"));
    let id = control.id;
    let (control, models, conditions, variants, variant_id, totals) = db::transaction(async |_| {
        let control = Control::find_or_fail(id).await?;
        let models =
            db::query!("SELECT id, name, archived FROM strategy_models WHERE control_id = {id} ORDER BY name_key")
                .select_as::<Choice>()
                .await?;
        let conditions =
            db::query!("SELECT id, name, archived FROM conditions WHERE control_id = {id} ORDER BY name_key")
                .select_as::<Choice>()
                .await?;
        let variants =
            db::query!("SELECT id, name, archived FROM evaluation_variants WHERE control_id = {id} ORDER BY name_key")
                .select_as::<Choice>()
                .await?;
        let variant_id = match &selection.variant {
            Some(selected) => variants.iter().find(|v| v.id.to_string() == *selected),
            None => variants.iter().find(|v| !v.archived),
        }
        .map(|v| v.id);
        let totals = if let Some(variant) = variant_id {
            db::query!(
                "SELECT model_id, condition_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable
                        FROM combination_totals WHERE control_id = {id} AND variant_id = {variant} AND has_evidence"
            )
            .select_as::<Totals>()
            .await?
        } else {
            Vec::new()
        };
        Ok((control, models, conditions, variants, variant_id, totals))
    })
    .await?;
    let control = json!({"id":id,"name":control.name,"archived":control.archived});
    let model_options = models;
    let condition_options = conditions;
    let models = selected(&model_options, selection.models.as_deref());
    let conditions = selected(&condition_options, selection.conditions.as_deref());
    let model_ids: Vec<_> = models.iter().map(|model| model.id).collect();
    let rows = if variant_id.is_some() && !conditions.is_empty() {
        rankings::matrix(models, &conditions, totals)
    } else {
        Vec::new()
    };
    Ok(inertia::render(
        "Controls/Rankings",
        props! {control, conditions, variants, variantId => variant_id, rows,
        modelOptions => model_options, conditionOptions => condition_options, modelIds => model_ids},
    ))
}
