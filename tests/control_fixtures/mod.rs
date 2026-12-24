use laravel::testing::prelude::*;
use serde_json::json;

pub async fn create_control(app: &Application, name: &str) -> String {
    let response = app.post("/controls").json(json!({"name":name})).await;
    response.assert_redirect_contains("/controls/");
    response.header("location").unwrap().to_owned()
}

pub fn reviewed_deletion(detail: &laravel::testing::TestResponse) -> serde_json::Value {
    let page = detail.assert_inertia();
    json!({"name":page.prop("control.name").unwrap(),"impact":page.prop("impact").unwrap()})
}
