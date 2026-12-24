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

pub async fn update(
    control: Control,
    entry: StrategyModel,
    Valid(mut input): Valid<metadata::Edit>,
) -> laravel::Result<Redirect> {
    if entry.control_id != control.id {
        laravel::abort!(404);
    }
    let name_key = metadata::prepare_name(&mut input.name)?;
    let target = control
        .models()
        .filter(StrategyModel::id.eq(entry.id) & StrategyModel::revision.eq(input.revision));
    definitions::edit(
        control
            .models()
            .filter(StrategyModel::name_key.eq(&name_key) & StrategyModel::id.ne(entry.id))
            .exists(),
        laravel::model::update!(target {
            name: input.name, name_key, description: input.description, revision += 1
        }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
