use super::{controls, metadata};
use crate::actions::definitions;
use crate::models::{Condition, Control};
use laravel::model::{create, update};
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
        control.id,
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

#[laravel::input(fills = Condition)]
#[validate(anyone)]
pub struct EditCondition {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[fill(skip)]
    revision: i64,
}

pub async fn update(
    control: Control,
    entry: Condition,
    Valid(mut input): Valid<EditCondition>,
) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    let target = control
        .conditions()
        .filter(Condition::id.eq(entry.id) & Condition::revision.eq(input.revision));

    definitions::edit(
        control
            .conditions()
            .filter(Condition::name_key.eq(&name_key) & Condition::id.ne(entry.id))
            .exists(),
        update!(target { name_key, revision += 1, ..input }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}

pub async fn destroy(
    control: Control,
    entry: Condition,
    Valid(input): Valid<metadata::DeleteDefinition>,
) -> laravel::Result<Redirect> {
    let target = control
        .conditions()
        .filter(Condition::id.eq(entry.id) & Condition::revision.eq(input.revision));
    definitions::delete(
        control.id,
        "condition_id",
        entry.id,
        input.is_confirmed_for(entry.id),
        target.delete(),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
