use laravel::model::model;
use laravel::str::Uuid;

#[model]
pub struct Condition {
    pub id: Uuid,
    pub control_id: Uuid,
    pub name: String,
}
