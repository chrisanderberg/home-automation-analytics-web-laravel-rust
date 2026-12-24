use super::{controls, metadata};
use crate::actions::definitions;
use crate::models::{Control, StrategyModel};
use laravel::model::{create, update};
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
        control.id,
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

#[laravel::input(fills = StrategyModel)]
#[validate(anyone)]
pub struct EditStrategyModel {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[fill(skip)]
    revision: i64,
}

pub async fn update(
    control: Control,
    entry: StrategyModel,
    Valid(mut input): Valid<EditStrategyModel>,
) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    let target = control
        .models()
        .filter(StrategyModel::id.eq(entry.id) & StrategyModel::revision.eq(input.revision));

    definitions::edit(
        control
            .models()
            .filter(StrategyModel::name_key.eq(&name_key) & StrategyModel::id.ne(entry.id))
            .exists(),
        update!(target { name_key, revision += 1, ..input }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}

pub async fn destroy(
    control: Control,
    entry: StrategyModel,
    Valid(input): Valid<metadata::DeleteDefinition>,
) -> laravel::Result<Redirect> {
    let target = control
        .models()
        .filter(StrategyModel::id.eq(entry.id) & StrategyModel::revision.eq(input.revision));
    definitions::delete(
        control.id,
        "model_id",
        entry.id,
        input.is_confirmed_for(entry.id),
        target.delete(),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
