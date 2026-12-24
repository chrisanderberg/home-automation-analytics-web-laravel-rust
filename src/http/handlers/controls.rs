use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;

use super::metadata;
use crate::actions::definitions;
use crate::models::{Condition, Control, EvaluationVariant, StrategyModel};

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Controls · Home Automation Analytics"));
    let controls = Control::query()
        .with_count_where(Control::models, StrategyModel::archived.eq(false))
        .with_count_where(Control::conditions, Condition::archived.eq(false))
        .with_count_where(Control::variants, EvaluationVariant::archived.eq(false))
        .order_by(Control::name.asc())
        .get()
        .await?;
    let mut protected = HashSet::<Uuid>::new();
    for row in db::query!("SELECT DISTINCT control_id FROM combination_totals WHERE has_evidence")
        .select()
        .await?
    {
        protected.insert(row.try_get("control_id")?);
    }
    let controls: Vec<_> = controls
        .iter()
        .map(|control| {
            let models = control.models.count();
            let conditions = control.conditions.count();
            let variants = control.variants.count();
            let (status, missing) = readiness(control.archived, models, conditions, variants);
            json!({
                "id": control.id, "name": control.name, "status": status, "missing": missing,
                "hasEvidence": protected.contains(&control.id), "models": models, "conditions": conditions, "variants": variants
            })
        })
        .collect();
    Ok(inertia::render("Controls/Index", props! { controls }))
}

#[laravel::input(fills = Control)]
#[validate(anyone)]
pub struct NewControl {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
}

pub async fn store(Valid(mut input): Valid<NewControl>) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    let control = db::transaction(async |_| {
        // SQLite takes the write lock before this check, including for concurrent creates.
        if Control::query()
            .filter(Control::name_key.eq(&name_key))
            .exists()
            .await?
        {
            invalid!(name => "A control with this name already exists.");
        }
        let control = create!(Control { name_key, ..input }).await?;
        create!(Condition {
            control_id: control.id,
            name: "All",
            name_key: "all"
        })
        .await?;
        create!(EvaluationVariant {
            control_id: control.id,
            name: "Default",
            name_key: "default"
        })
        .await?;
        Ok(control)
    })
    .await?;
    Ok(redirect!(show, &control))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Managed<T> {
    #[serde(flatten)]
    entry: T,
    has_evidence: bool,
}

pub async fn show(control: Control) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Control · Home Automation Analytics"));
    let models = control.models().order_by(StrategyModel::name.asc()).get().await?;
    let conditions = control.conditions().order_by(Condition::name.asc()).get().await?;
    let variants = control.variants().order_by(EvaluationVariant::name.asc()).get().await?;
    let (status, missing) = readiness(
        control.archived,
        models.iter().filter(|entry| !entry.archived).count() as u64,
        conditions.iter().filter(|entry| !entry.archived).count() as u64,
        variants.iter().filter(|entry| !entry.archived).count() as u64,
    );
    let protected = protected_definitions(control.id).await?;
    let control = Managed {
        entry: control,
        has_evidence: !protected.models.is_empty(),
    };
    let models: Vec<_> = models
        .iter()
        .map(|entry| Managed {
            entry,
            has_evidence: protected.models.contains(&entry.id),
        })
        .collect();
    let conditions: Vec<_> = conditions
        .iter()
        .map(|entry| Managed {
            entry,
            has_evidence: protected.conditions.contains(&entry.id),
        })
        .collect();
    let variants: Vec<_> = variants
        .iter()
        .map(|entry| Managed {
            entry,
            has_evidence: protected.variants.contains(&entry.id),
        })
        .collect();
    Ok(inertia::render(
        "Controls/Show",
        props! { control, models, conditions, variants, status, missing },
    ))
}

#[derive(Default)]
struct ProtectedDefinitions {
    models: HashSet<Uuid>,
    conditions: HashSet<Uuid>,
    variants: HashSet<Uuid>,
}

async fn protected_definitions(control_id: Uuid) -> laravel::Result<ProtectedDefinitions> {
    #[derive(Clone, Copy, Debug, Serialize, serde::Deserialize, Enum)]
    #[serde(rename_all = "snake_case")]
    enum Group {
        Model,
        Condition,
        Variant,
    }

    #[derive(db::FromRow)]
    struct ProtectedDefinition {
        kind: Group,
        id: Uuid,
    }

    let mut protected = ProtectedDefinitions::default();
    let rows = db::query!(
        "SELECT 'model' AS kind, model_id AS id FROM combination_totals
         WHERE control_id = {control_id} AND has_evidence
         UNION
         SELECT 'condition', condition_id FROM combination_totals
         WHERE control_id = {control_id} AND has_evidence
         UNION
         SELECT 'variant', variant_id FROM combination_totals
         WHERE control_id = {control_id} AND has_evidence"
    )
    .select_as::<ProtectedDefinition>()
    .await?;
    for row in rows {
        let ids = match row.kind {
            Group::Model => &mut protected.models,
            Group::Condition => &mut protected.conditions,
            Group::Variant => &mut protected.variants,
        };
        ids.insert(row.id);
    }
    Ok(protected)
}

#[laravel::input(fills = Control)]
#[validate(anyone)]
pub struct EditControl {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[fill(skip)]
    revision: i64,
}

pub async fn update(control: Control, Valid(mut input): Valid<EditControl>) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    let target = Control::query().filter(Control::id.eq(control.id) & Control::revision.eq(input.revision));

    definitions::edit(
        Control::query()
            .filter(Control::name_key.eq(&name_key) & Control::id.ne(control.id))
            .exists(),
        update!(target { name_key, revision += 1, ..input }),
    )
    .await?;
    Ok(redirect!(show, &control))
}

fn readiness(archived: bool, models: u64, conditions: u64, variants: u64) -> (&'static str, Vec<&'static str>) {
    let missing: Vec<_> = [
        (models, "model"),
        (conditions, "condition"),
        (variants, "evaluation variant"),
    ]
    .into_iter()
    .filter_map(|(count, kind)| (count == 0).then_some(kind))
    .collect();
    let status = if archived {
        "Archived"
    } else if missing.is_empty() {
        "Ready"
    } else {
        "Incomplete"
    };
    (status, missing)
}
