use laravel::model::model;
use laravel::str::Uuid;

#[model]
pub struct StrategyModel {
    pub id: Uuid,
    #[default]
    pub revision: i64,
    #[serde(skip)]
    pub control_id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub name_key: String,
    pub description: Option<String>,
    #[default]
    pub archived: bool,
}
