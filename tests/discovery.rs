use laravel::testing::prelude::*;

const LIST: &str = "/api/v1/controls";
const LOOKUP: &str = "/api/v1/controls/lookup";

fn disabled() -> Application {
    app::testing::configure().with_env("ANALYTICS_API_TOKEN", "").create()
}

fn short() -> Application {
    app::testing::configure()
        .with_env("ANALYTICS_API_TOKEN", "x".repeat(31))
        .create()
}

#[laravel::test(app = disabled)]
async fn discovery_without_configuration_leaves_management_available(app: Application) {
    app.get("/").await.assert_ok();
    app.get("/api/version").await.assert_ok();
    app.get(LIST).await.assert_status(503);
}

#[laravel::test(app = short)]
async fn discovery_with_a_short_token_is_unavailable(app: Application) {
    app.post(LOOKUP).json(json!({})).await.assert_status(503);
}

fn token() -> String {
    "x".repeat(32)
}

fn configured() -> Application {
    app::testing::configure()
        .with_env("ANALYTICS_API_TOKEN", token())
        .create()
}

#[laravel::test(app = configured)]
async fn discovery_challenges_before_reading_input(app: Application) {
    for response in [
        app.get(LIST).await,
        app.get(LIST).token("y".repeat(32)).await,
        app.get(LIST)
            .header("authorization", format!("Basic {}", token()))
            .await,
        app.get(LIST).token(format!("{}, Bearer {}", token(), token())).await,
        app.post(LOOKUP)
            .header("content-type", "application/json")
            .body("{")
            .await,
    ] {
        response
            .assert_status(401)
            .assert_header("www-authenticate", "Bearer")
            .assert_exact_json(json!({"error":"unauthorized"}));
    }
    app.get(LIST)
        .token(token())
        .await
        .assert_ok()
        .assert_exact_json(json!([]));
    app.get("/").await.assert_ok();
    app.get("/api/version").await.assert_ok();
}

async fn create_control(app: &Application, name: &str) -> String {
    let response = app
        .post("/controls")
        .json(json!({"name":name, "description":"Synthetic"}))
        .await;
    response.assert_redirect_contains("/controls/");
    response
        .header("location")
        .unwrap()
        .rsplit('/')
        .next()
        .unwrap()
        .to_owned()
}

#[laravel::test(app = configured)]
async fn discovery_lists_only_public_identity_fields(app: Application) {
    let id = create_control(&app, "Porch").await;
    app.get(LIST).token(token()).await.assert_ok().assert_exact_json(json!([
        {"id":id,"name":"Porch","archived":false}
    ]));
}

#[laravel::test(app = configured)]
async fn discovery_resolves_archived_controls_and_current_name_holders(app: Application) {
    use app::models::Control;
    use laravel::model::update;

    let first = create_control(&app, "Straße Nord").await;
    let other = create_control(&app, "Porch").await;
    update!(Control::query().filter(Control::name.eq("Straße Nord")) { archived: true })
        .await
        .unwrap();
    let archived = json!({"id":first,"name":"Straße Nord","archived":true});
    app.get(LIST)
        .token(token())
        .await
        .assert_ok()
        .assert_similar_json(json!([
            archived, {"id":other,"name":"Porch","archived":false}
        ]));
    let query = json!({"name":" STRASSE\u{2003}  nord "});
    app.post(LOOKUP)
        .token(token())
        .json(query.clone())
        .await
        .assert_ok()
        .assert_exact_json(archived);
    update!(Control::query().filter(Control::name.eq("Straße Nord")) {
        name: "Former", name_key: "former"
    })
    .await
    .unwrap();
    app.post(LOOKUP)
        .token(token())
        .json(query.clone())
        .await
        .assert_status(404)
        .assert_exact_json(json!({"error":"control_not_found"}));
    let replacement = create_control(&app, "Strasse Nord").await;
    assert!(first != replacement);
    app.post(LOOKUP)
        .token(token())
        .json(query)
        .await
        .assert_ok()
        .assert_exact_json(json!({"id":replacement,"name":"Strasse Nord","archived":false}));
}

#[laravel::test(app = configured)]
async fn discovery_rejects_malformed_lookup_without_echoing_input(app: Application) {
    for body in [
        "{",
        "{}",
        "null",
        "[]",
        r#"["Test"]"#,
        r#"{"name":42}"#,
        r#"{"name":"  "}"#,
        r#"{"name":"Test","name":"Other"}"#,
        r#"{"name":"Test","extra":1}"#,
        &json!({"name":"灯".repeat(101)}).to_string(),
    ] {
        app.post(LOOKUP)
            .token(token())
            .header("content-type", "application/json")
            .body(body.to_owned())
            .await
            .assert_status(400)
            .assert_exact_json(json!({"error":"invalid_lookup"}));
    }
    app.post(LOOKUP)
        .token(token())
        .form([("name", "Test")])
        .await
        .assert_status(400);
    app.post(LOOKUP)
        .token(token())
        .json(json!({"name":"灯".repeat(100)}))
        .await
        .assert_status(404);
}

#[laravel::test(app = configured)]
async fn discovery_uses_only_the_normalized_body_name(app: Application) {
    let name = format!("{} B", "灯".repeat(98));
    let id = create_control(&app, &name).await;
    let url = format!("{LOOKUP}?name=Other");
    app.post(&url)
        .token(token())
        .json(json!({}))
        .await
        .assert_status(400)
        .assert_exact_json(json!({"error":"invalid_lookup"}));
    app.post(&url)
        .token(token())
        .json(json!({"name":name.replace(' ', "  \u{2003} ")}))
        .await
        .assert_ok()
        .assert_exact_json(json!({"id":id,"name":name,"archived":false}));
}
