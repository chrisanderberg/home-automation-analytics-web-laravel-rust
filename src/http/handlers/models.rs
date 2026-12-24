use super::{controls, metadata};
use crate::actions::definitions;
use crate::models::{Control, StrategyModel};
use laravel::model::create;
use laravel::prelude::*;

#[laravel::input(fills = StrategyModel)]
#[validate(anyone)]
pub struct NewModel {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
}

pub async fn store(control: Control, Valid(mut input): Valid<NewModel>) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    definitions::create(
        control.models().filter(StrategyModel::name_key.eq(&name_key)).exists(),
        "A model with this name already exists.",
        create!(StrategyModel {
            control_id: control.id,
            name_key,
            ..input
        }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
