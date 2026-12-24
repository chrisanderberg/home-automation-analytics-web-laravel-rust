use crate::models::Control;
use laravel::validation::invalid;

pub(super) fn prepare_name(name: &mut String) -> laravel::Result<String> {
    *name = Control::display_name(name);
    if name.chars().count() > 100 {
        invalid!(name => "Use at most 100 characters for the name.");
    }
    Ok(Control::matching_key(name))
}

#[laravel::input]
#[validate(anyone)]
pub struct DeleteDefinition {
    pub confirmed: bool,
    pub id: String,
    pub revision: i64,
}
