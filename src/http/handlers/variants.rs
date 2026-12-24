use super::{controls, metadata};
use crate::actions::definitions;
use crate::models::{Control, EvaluationVariant};
use laravel::model::{create, update};
use laravel::prelude::*;

#[laravel::input(fills = EvaluationVariant)]
#[validate(anyone)]
pub struct NewEvaluationVariant {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
}

pub async fn store(control: Control, Valid(mut input): Valid<NewEvaluationVariant>) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    definitions::create(
        control.id,
        control
            .variants()
            .filter(EvaluationVariant::name_key.eq(&name_key))
            .exists(),
        "An evaluation variant with this name already exists.",
        create!(EvaluationVariant {
            control_id: control.id,
            name_key,
            ..input
        }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}

#[laravel::input(fills = EvaluationVariant)]
#[validate(anyone)]
pub struct EditEvaluationVariant {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[fill(skip)]
    revision: i64,
}

pub async fn update(
    control: Control,
    entry: EvaluationVariant,
    Valid(mut input): Valid<EditEvaluationVariant>,
) -> laravel::Result<Redirect> {
    let name_key = metadata::prepare_name(&mut input.name)?;
    let target = control
        .variants()
        .filter(EvaluationVariant::id.eq(entry.id) & EvaluationVariant::revision.eq(input.revision));

    definitions::edit(
        control
            .variants()
            .filter(EvaluationVariant::name_key.eq(&name_key) & EvaluationVariant::id.ne(entry.id))
            .exists(),
        update!(target { name_key, revision += 1, ..input }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}

pub async fn destroy(
    control: Control,
    entry: EvaluationVariant,
    Valid(input): Valid<metadata::DeleteDefinition>,
) -> laravel::Result<Redirect> {
    let target = control
        .variants()
        .filter(EvaluationVariant::id.eq(entry.id) & EvaluationVariant::revision.eq(input.revision));
    definitions::delete(
        control.id,
        "variant_id",
        entry.id,
        input.is_confirmed_for(entry.id),
        target.delete(),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
