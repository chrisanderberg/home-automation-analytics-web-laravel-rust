use super::{controls, metadata};
use crate::actions::definitions;
use crate::models::{Control, EvaluationVariant};
use laravel::model::create;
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

pub async fn update(
    control: Control,
    entry: EvaluationVariant,
    Valid(mut input): Valid<metadata::Edit>,
) -> laravel::Result<Redirect> {
    if entry.control_id != control.id {
        laravel::abort!(404);
    }
    let name_key = metadata::prepare_name(&mut input.name)?;
    let target = control
        .variants()
        .filter(EvaluationVariant::id.eq(entry.id) & EvaluationVariant::revision.eq(input.revision));
    definitions::edit(
        control
            .variants()
            .filter(EvaluationVariant::name_key.eq(&name_key) & EvaluationVariant::id.ne(entry.id))
            .exists(),
        laravel::model::update!(target {
            name: input.name, name_key, description: input.description, revision += 1
        }),
    )
    .await?;
    Ok(redirect!(controls::show, &control))
}
