use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde_json::json;

pub async fn show() -> Page {
    head::merge(Head::new().exact_title("Home Automation Analytics"));
    inertia::render(
        "Welcome",
        props! {
            control => "Evening lighting",
            sunset => json!({ "tight": 84, "wide": 91 }),
            fixed => json!({ "tight": 62, "wide": 96 }),
        },
    )
}
