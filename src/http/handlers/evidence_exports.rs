use crate::models::Control;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use serde::Serialize;

const HEADER: &str = "control_id,control_name,control_archived,model_id,model_name,model_archived,condition_id,condition_name,condition_archived,variant_id,variant_name,variant_archived,acceptable_ms,unacceptable_ms,to_acceptable,to_unacceptable\r\n";

#[derive(db::FromRow, Serialize)]
struct Combination {
    control_id: String,
    control_name: String,
    control_archived: bool,
    model_id: String,
    model_name: String,
    model_archived: bool,
    condition_id: String,
    condition_name: String,
    condition_archived: bool,
    variant_id: String,
    variant_name: String,
    variant_archived: bool,
    acceptable_ms: i64,
    unacceptable_ms: i64,
    to_acceptable: i64,
    to_unacceptable: i64,
}

pub async fn show(control: Control) -> laravel::Result<Download> {
    let id = control.id;
    let stamp = laravel::now().format("%Y%m%dT%H%M%SZ");
    // Read control metadata again so every field shares the same SQLite snapshot.
    let mut rows = db::query!(
        "SELECT x.id AS control_id, x.name AS control_name, x.archived AS control_archived,
                m.id AS model_id, m.name AS model_name, m.archived AS model_archived,
                c.id AS condition_id, c.name AS condition_name, c.archived AS condition_archived,
                v.id AS variant_id, v.name AS variant_name, v.archived AS variant_archived,
                COALESCE(t.acceptable_ms, 0) AS acceptable_ms,
                COALESCE(t.unacceptable_ms, 0) AS unacceptable_ms,
                COALESCE(t.to_acceptable, 0) AS to_acceptable,
                COALESCE(t.to_unacceptable, 0) AS to_unacceptable
         FROM controls x
         JOIN strategy_models m ON m.control_id = x.id
         JOIN conditions c ON c.control_id = x.id
         JOIN evaluation_variants v ON v.control_id = x.id
         LEFT JOIN combination_totals t ON t.control_id = x.id AND t.model_id = m.id
             AND t.condition_id = c.id AND t.variant_id = v.id
         WHERE x.id = {id}
         ORDER BY m.name, c.name, v.name, m.id, c.id, v.id"
    )
    .cursor_as::<Combination>();
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .terminator(csv::Terminator::CRLF)
        .from_writer(HEADER.as_bytes().to_vec());
    while let Some(row) = rows.try_next().await? {
        writer.serialize(row)?;
    }
    let bytes = writer.into_inner().map_err(|error| error.into_error())?;
    Ok(Download::new(format!("evidence-{id}-{stamp}.csv"), bytes)
        .content_type("text/csv; charset=utf-8")
        .with_header("cache-control", "no-store"))
}

pub mod api {
    use super::*;
    use laravel::str::Uuid;
    use serde_json::json;

    pub async fn show(Params(control_id): Params<String>) -> laravel::Result<Response> {
        let missing = || Json(json!({"error":"control_not_found"})).with_status(404);
        if control_id.len() != 36 {
            return Ok(missing());
        }
        let Ok(id) = control_id.parse::<Uuid>() else {
            return Ok(missing());
        };
        let Some(control) = Control::find(id).await? else {
            return Ok(missing());
        };
        Ok(super::show(control).await?.into_response())
    }
}
