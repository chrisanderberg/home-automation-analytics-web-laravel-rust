use super::{Condition, EvaluationVariant, StrategyModel};
use laravel::model::{HasMany, model};
use laravel::str::Uuid;

#[model]
pub struct Control {
    pub id: Uuid,
    #[default]
    pub revision: i64,
    pub name: String,
    #[serde(skip)]
    pub name_key: String,
    pub description: Option<String>,
    #[default]
    #[serde(skip)]
    pub archived: bool,
    #[has_many]
    pub models: HasMany<StrategyModel>,
    #[has_many]
    pub conditions: HasMany<Condition>,
    #[has_many]
    pub variants: HasMany<EvaluationVariant>,
}

impl Control {
    pub fn display_name(name: &str) -> String {
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn matching_key(display_name: &str) -> String {
        icu_casemap::CaseMapper::new().fold_string(display_name).into_owned()
    }
}
