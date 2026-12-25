use crate::actions::evidence::{self, Acceptance, Contribution};
use crate::http::middleware::ContributionKey;
use crate::http::{contribution_error, duplicate_contribution, invalid_payload};
use crate::models::Control;
use laravel::db;
use laravel::head::{self, Head};
use laravel::http::NoContent;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Evidence {
    freshness: String,
    model_id: Uuid,
    condition_id: Uuid,
    variant_id: Uuid,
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

#[derive(db::FromRow, Serialize)]
struct Choice {
    id: Uuid,
    name: String,
    archived: bool,
}

pub async fn index(control: Control) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Evidence · Home Automation Analytics"));
    let (control, rows, models, conditions, variants) = db::transaction(async |_| {
        // Route binding precedes the snapshot shared by the rows and filters.
        let id = control.id;
        let control = Control::find_or_fail(id).await?;
        // Transport exact integers as decimal strings beyond JavaScript's safe range.
        let rows = db::query!(
            "SELECT t.freshness, t.model_id, t.condition_id, t.variant_id, m.name AS model, m.archived AS model_archived,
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
        let models = db::query!("SELECT id, name, archived FROM strategy_models WHERE control_id = {id} ORDER BY name")
            .select_as::<Choice>()
            .await?;
        let conditions = db::query!("SELECT id, name, archived FROM conditions WHERE control_id = {id} ORDER BY name")
            .select_as::<Choice>()
            .await?;
        let variants =
            db::query!("SELECT id, name, archived FROM evaluation_variants WHERE control_id = {id} ORDER BY name")
                .select_as::<Choice>()
                .await?;
        let control = json!({"id": id, "name": control.name, "archived": control.archived});
        Ok((control, rows, models, conditions, variants))
    })
    .await?;
    Ok(inertia::render(
        "Controls/Evidence",
        props! { control, rows, models, conditions, variants, refreshedAt => laravel::now().timestamp().as_millisecond() },
    ))
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ResetEvidence {
    #[validate(accepted)]
    confirmed: bool,
    model_id: String,
    condition_id: String,
    variant_id: String,
    acceptable_ms: String,
    unacceptable_ms: String,
    to_acceptable: String,
    to_unacceptable: String,
    #[validate(required)]
    freshness: String,
}

pub async fn destroy(control: Control, Valid(input): Valid<ResetEvidence>) -> laravel::Result<Redirect> {
    let id = control.id;
    let ResetEvidence {
        model_id,
        condition_id,
        variant_id,
        acceptable_ms,
        unacceptable_ms,
        to_acceptable,
        to_unacceptable,
        freshness,
        ..
    } = input;
    db::transaction(async |_| {
        let cleared = db::query!(
            "DELETE FROM combination_totals WHERE control_id = {id} AND model_id = {model_id}
             AND condition_id = {condition_id} AND variant_id = {variant_id} AND has_evidence
             AND freshness = {freshness}
             AND CAST(acceptable_ms AS TEXT) = {acceptable_ms}
             AND CAST(unacceptable_ms AS TEXT) = {unacceptable_ms}
             AND CAST(to_acceptable AS TEXT) = {to_acceptable}
             AND CAST(to_unacceptable AS TEXT) = {to_unacceptable}"
        )
        .delete()
        .await?;
        if cleared == 0 {
            if db::query!(
                "SELECT 1 FROM combination_totals WHERE control_id = {id} AND model_id = {model_id}
                AND condition_id = {condition_id} AND variant_id = {variant_id} AND has_evidence"
            )
            .select_one()
            .await?
            .is_some()
            {
                invalid!(confirmed => "Evidence changed. Review the current totals and confirm again.");
            }
            invalid!(confirmed => "Evidence was already cleared or this combination is unavailable.");
        }
        Ok(())
    })
    .await?;
    Ok(redirect!(index, &control))
}

pub async fn store(request: Request) -> Response {
    let Some(input) = parse_contribution(&request).await else {
        return invalid_payload();
    };
    let key = request
        .extension::<ContributionKey>()
        .expect("contribution middleware")
        .0;
    match evidence::accept(key, input).await {
        Ok(Acceptance::InvalidPayload) => invalid_payload(),
        Ok(Acceptance::InvalidCombination) => Json(json!({"error":"invalid_combination"})).with_status(422),
        Ok(Acceptance::InactiveCombination) => Json(json!({"error":"inactive_combination"})).with_status(422),
        Ok(Acceptance::Duplicate) => duplicate_contribution(),
        Ok(Acceptance::Overflow) => Json(json!({"error":"aggregate_overflow"})).with_status(422),
        Ok(Acceptance::Accepted) => NoContent.into_response(),
        Err(error) => contribution_error(error),
    }
}

async fn parse_contribution(request: &Request) -> Option<Contribution> {
    // Laravel's input map loses repeated fields and Serde also accepts positional arrays.
    let bytes = request.content()?;
    let body = serde_json::from_slice::<Value>(bytes).ok()?;
    for field in ["control_id", "model_id", "condition_id", "variant_id"] {
        // Uuid also accepts compact, braced and URN forms outside discovery's contract.
        if body.get(field)?.as_str()?.len() != 36 {
            return None;
        }
    }
    serde_json::from_slice::<Contribution>(bytes).ok()?;
    request.validate::<Contribution>().await.ok()
}
