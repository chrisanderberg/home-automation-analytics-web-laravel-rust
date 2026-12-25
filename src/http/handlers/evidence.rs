use crate::models::Control;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde::Serialize;
use serde_json::json;

#[derive(db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Evidence {
    model: String,
    model_archived: bool,
    condition: String,
    condition_archived: bool,
    variant: String,
    variant_archived: bool,
    acceptable_ms: String,
    unacceptable_ms: String,
    to_acceptable: String,
    to_unacceptable: String,
}

pub async fn index(control: Control) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Evidence · Home Automation Analytics"));
    let id = control.id;
    // Transport exact integers as decimal strings beyond JavaScript's safe range.
    let rows = db::query!(
        "SELECT m.name AS model, m.archived AS model_archived,
                c.name AS condition, c.archived AS condition_archived,
                v.name AS variant, v.archived AS variant_archived,
                CAST(t.acceptable_ms AS TEXT) AS acceptable_ms,
                CAST(t.unacceptable_ms AS TEXT) AS unacceptable_ms,
                CAST(t.to_acceptable AS TEXT) AS to_acceptable,
                CAST(t.to_unacceptable AS TEXT) AS to_unacceptable
         FROM combination_totals t
         JOIN strategy_models m ON m.id = t.model_id
         JOIN conditions c ON c.id = t.condition_id
         JOIN evaluation_variants v ON v.id = t.variant_id
         WHERE t.control_id = {id} AND t.has_evidence
         ORDER BY m.name, c.name, v.name"
    )
    .select_as::<Evidence>()
    .await?;
    let control = json!({"id": id, "name": control.name, "archived": control.archived});
    Ok(inertia::render("Controls/Evidence", props! { control, rows }))
}
