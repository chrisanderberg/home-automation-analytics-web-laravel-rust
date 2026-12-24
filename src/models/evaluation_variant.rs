use laravel::model::model;
use laravel::str::Uuid;

#[model]
pub struct EvaluationVariant {
    pub id: Uuid,
    pub control_id: Uuid,
    pub name: String,
}
