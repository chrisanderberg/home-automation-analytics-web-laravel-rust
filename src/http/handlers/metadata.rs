use crate::models::Control;
use laravel::{str::Uuid, validation::invalid};

pub(super) fn prepare_name(name: &mut String) -> laravel::Result<String> {
    *name = Control::display_name(name);
    if name.is_empty() {
        invalid!(name => "The name field is required.");
    }
    if name.chars().count() > 100 {
        invalid!(name => "Use at most 100 characters for the name.");
    }
    Ok(Control::matching_key(name))
}

#[laravel::input]
#[validate(anyone)]
pub struct DeleteDefinition {
    confirmed: bool,
    id: String,
    pub revision: i64,
}

impl DeleteDefinition {
    pub(super) fn is_confirmed_for(&self, id: Uuid) -> bool {
        self.confirmed && self.id == id.to_string()
    }
}
