use super::{controls, metadata};
use crate::actions::definitions;
use crate::models::{Condition, Control};
use laravel::model::create;
use laravel::prelude::*;

#[laravel::input(fills = Condition)]
#[validate(anyone)]
pub struct NewCondition {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
}

pub async fn store(control: Control, Valid(mut input): Valid<NewCondition>) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    definitions::create(
        control.conditions().filter(Condition::name_key.eq(&name_key)).exists(),
        "A condition with this name already exists.",
        create!(Condition {
            control_id: control.id,
            name_key,
            ..input
        }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
