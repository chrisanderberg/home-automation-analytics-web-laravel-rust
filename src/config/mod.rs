mod cors;
mod database;
pub mod services;

#[derive(Clone, laravel::config::Section)]
struct Trial {
    #[env("HAA_TRIAL")]
    banner: Option<String>,
}

pub(crate) fn trial_banner() -> Option<String> {
    let config = laravel::config();
    if config.app.env.as_str() != "trial" {
        return None;
    }

    config.section::<Trial>().banner.clone()
}

#[derive(Clone, laravel::config::Section)]
pub(crate) struct Analytics {
    #[env("ANALYTICS_API_TOKEN")]
    pub token: Option<String>,
}
