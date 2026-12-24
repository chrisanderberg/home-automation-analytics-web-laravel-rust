use super::controls;
use crate::models::{Condition, Control};
use laravel::model::create;
use laravel::prelude::*;
use laravel::{db, validation::invalid};

#[laravel::input(fills = Condition)]
#[validate(anyone)]
pub struct NewCondition {
    #[validate(required)]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
}

pub async fn store(control: Control, Valid(mut input): Valid<NewCondition>) -> laravel::Result<Redirect> {
    input.name = super::metadata::display_name(&input.name)?;
    let name_key = super::metadata::name_key(&input.name);
    db::transaction(async |_| {
        if control
            .conditions()
            .filter(Condition::name_key.eq(&name_key))
            .exists()
            .await?
        {
            invalid!(name => "A condition with this name already exists.");
        }
        create!(Condition {
            control_id: control.id,
            name_key,
            ..input
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok(redirect!(controls::show, &control))
}
