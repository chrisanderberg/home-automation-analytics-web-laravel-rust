use laravel::model::model;
use laravel::str::Uuid;

#[model]
pub struct EvaluationVariant {
    pub id: Uuid,
    #[default]
    pub revision: i64,
    #[serde(skip)]
    pub control_id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub name_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[default]
    pub archived: bool,
}
