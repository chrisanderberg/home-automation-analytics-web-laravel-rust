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
}

pub async fn index(control: Control, Query(selection): Query<Selection>) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Rankings · Home Automation Analytics"));
    let id = control.id;
    let (control, models, conditions, variants, variant_id, totals) = db::transaction(async |_| {
        let control = Control::find_or_fail(id).await?;
        let models = db::query!(
            "SELECT id, name FROM strategy_models WHERE control_id = {id} AND NOT archived ORDER BY name_key"
        )
        .select_as::<Choice>()
        .await?;
        let conditions =
            db::query!("SELECT id, name FROM conditions WHERE control_id = {id} AND NOT archived ORDER BY name_key")
                .select_as::<Choice>()
                .await?;
        let variants = db::query!(
            "SELECT id, name FROM evaluation_variants WHERE control_id = {id} AND NOT archived ORDER BY name_key"
        )
        .select_as::<Choice>()
        .await?;
        let variant_id = match &selection.variant {
            Some(selected) => variants.iter().find(|v| v.id.to_string() == *selected),
            None => variants.first(),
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
    let rows = if variant_id.is_some() {
        rankings::matrix(models, &conditions, totals)
    } else {
        Vec::new()
    };
    Ok(inertia::render(
        "Controls/Rankings",
        props! {control, conditions, variants, variantId => variant_id, rows},
    ))
}
