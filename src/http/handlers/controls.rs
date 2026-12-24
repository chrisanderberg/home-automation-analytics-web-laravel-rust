use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Condition, Control, EvaluationVariant};

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Controls · Home Automation Analytics"));
    let controls = Control::query()
        .with_count(Control::conditions)
        .with_count(Control::variants)
        .order_by(Control::name.asc())
        .get()
        .await?;
    let controls: Vec<_> = controls
        .iter()
        .map(|control| {
            json!({
                "id": control.id, "name": control.name, "status": "Incomplete",
                "models": 0, "conditions": control.conditions.count(), "variants": control.variants.count()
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
    input.name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if input.name.chars().count() > 100 {
        invalid!(name => "Use at most 100 characters for the name.");
    }
    let name_key = icu_casemap::CaseMapper::new().fold_string(&input.name).into_owned();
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
            name: "All"
        })
        .await?;
        create!(EvaluationVariant {
            control_id: control.id,
            name: "Default"
        })
        .await?;
        Ok(control)
    })
    .await?;
    Ok(redirect!(show, &control))
}

pub async fn show(control: Control) -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Control · Home Automation Analytics"));
    let conditions = control.conditions().get().await?;
    let conditions: Vec<_> = conditions
        .iter()
        .map(|entry| json!({"id": entry.id, "name": entry.name}))
        .collect();
    let variants = control.variants().get().await?;
    let variants: Vec<_> = variants
        .iter()
        .map(|entry| json!({"id": entry.id, "name": entry.name}))
        .collect();
    Ok(inertia::render(
        "Controls/Show",
        props! { control, models => json!([]), conditions, variants },
    ))
}
