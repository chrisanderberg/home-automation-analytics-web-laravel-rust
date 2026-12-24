use super::{Condition, EvaluationVariant};
use laravel::model::{HasMany, model};
use laravel::str::Uuid;

#[model]
pub struct Control {
    pub id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub name_key: String,
    pub description: Option<String>,
    #[has_many]
    pub conditions: HasMany<Condition>,
    #[has_many]
    pub variants: HasMany<EvaluationVariant>,
}
