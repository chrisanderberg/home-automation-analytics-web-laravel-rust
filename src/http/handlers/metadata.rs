use laravel::validation::invalid;

pub fn display_name(raw: &str) -> laravel::Result<String> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() > 100 {
        invalid!(name => "Use at most 100 characters for the name.");
    }
    Ok(name)
}

pub fn name_key(name: &str) -> String {
    icu_casemap::CaseMapper::new().fold_string(name).into_owned()
}

pub fn prepare_name(name: &mut String) -> laravel::Result<String> {
    *name = display_name(name)?;
    Ok(name_key(name))
}
