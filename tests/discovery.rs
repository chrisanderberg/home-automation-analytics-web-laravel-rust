use laravel::testing::prelude::*;

const EVIDENCE: &str = "/api/v1/evidence";
const LIST: &str = "/api/v1/controls";
const LOOKUP: &str = "/api/v1/controls/lookup";

const DEFINITION: &str = "/api/v1/definitions/lookup";
const EXPERIMENT: &str = "/api/v1/experiments/lookup";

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
    app.post(EVIDENCE).await.assert_status(503);
}

#[laravel::test(app = short)]
async fn discovery_with_a_short_token_is_unavailable(app: Application) {
    for path in [LOOKUP, DEFINITION, EXPERIMENT, EVIDENCE] {
        app.post(path)
            .json(json!({}))
            .await
            .assert_status(503)
            .assert_header_missing("retry-after")
            .assert_exact_json(json!({"error":"discovery_unavailable"}));
    }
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
        app.post(EVIDENCE).body("{").await,
        app.get(LIST).token("y".repeat(32)).await,
        app.get(LIST)
            .header("authorization", format!("Basic {}", token()))
            .await,
        app.get(LIST).token(format!("{}, Bearer {}", token(), token())).await,
        app.post(DEFINITION).body("{").await,
        app.post(EXPERIMENT).token("y".repeat(32)).body("{").await,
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
    app.put(format!("/controls/{first}/archive")).await.assert_redirect();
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
    for path in [LOOKUP, EXPERIMENT] {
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
            app.post(path)
                .token(token())
                .header("content-type", "application/json")
                .body(body.to_owned())
                .await
                .assert_status(400)
                .assert_exact_json(json!({"error":"invalid_lookup"}));
        }
        app.post(path)
            .token(token())
            .form([("name", "Test")])
            .await
            .assert_status(400);
        app.post(path)
            .token(token())
            .json(json!({"name":"灯".repeat(100)}))
            .await
            .assert_status(404);
    }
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

#[laravel::test(app = configured)]
async fn discovery_resolves_each_kind_with_independent_archive_states(app: Application) {
    let id = create_control(&app, "Lighting").await;
    let path = format!("/controls/{id}");
    let groups = [
        ("models", "model"),
        ("conditions", "condition"),
        ("variants", "evaluation_variant"),
    ];
    for (group, _) in groups {
        app.post(format!("{path}/{group}"))
            .json(json!({"name":"Straße Nord","description":"Synthetic"}))
            .await
            .assert_redirect();
    }
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let condition = page.prop("conditions.1.id").unwrap().as_str().unwrap();
    app.put(format!("{path}/conditions/{condition}/archive"))
        .await
        .assert_redirect();
    for suspended in [false, true] {
        if suspended {
            app.put(format!("{path}/archive")).await.assert_redirect();
        }
        for (group, kind) in groups {
            let index = if group == "models" { 0 } else { 1 };
            let entry = page.prop(&format!("{group}.{index}.id")).unwrap();
            app.post(DEFINITION)
                .token(token())
                .json(json!({"control_id":id, "kind":kind,"name":" STRASSE\u{2003}  nord "}))
                .await
                .assert_ok()
                .assert_header("cache-control", "no-store")
                .assert_exact_json(
                    json!({"id":entry,"name":"Straße Nord","archived":kind=="condition","control_archived":suspended}),
                );
        }
    }
}

#[laravel::test(app = configured)]
async fn discovery_rejects_malformed_references_before_lookup(app: Application) {
    let id = "00000000-0000-4000-8000-000000000001";
    for body in [
        json!({"control_id":id,"kind":"unknown","name":"All"}),
        json!({"control_id":format!(" {id} "),"kind":"condition","name":"All"}),
        json!({"control_id":id.replace('-',""),"kind":"condition","name":"All"}),
        json!({"control_id":id,"kind":{"condition":null},"name":"All"}),
        json!({"control_id":id,"kind":" condition ","name":"All"}),
        json!({"control_id":"bad","kind":"condition","name":"All"}),
        json!({"control_id":id,"kind":"condition","name":" "}),
        json!({"control_id":id,"kind":"condition","name":"A".repeat(101)}),
        json!({"control_id":id,"kind":"condition","name":42}),
        json!({"control_id":id,"kind":"condition","name":"All","extra":true}),
        json!({"control_id":id,"kind":"condition"}),
        json!({"control_id":id,"name":"All"}),
        json!({"kind":"condition","name":"All"}),
        json!([id, "condition", "All"]),
    ] {
        app.post(format!("{DEFINITION}?name=All&kind=condition&control_id={id}"))
            .token(token())
            .json(body)
            .await
            .assert_status(400)
            .assert_exact_json(json!({"error":"invalid_lookup"}));
    }
    for body in [
        "{".to_owned(),
        "null".to_owned(),
        format!(r#"{{"control_id":"{id}","kind":"model","kind":"condition","name":"All"}}"#),
    ] {
        app.post(DEFINITION)
            .token(token())
            .header("content-type", "application/json")
            .body(body)
            .await
            .assert_status(400)
            .assert_exact_json(json!({"error":"invalid_lookup"}));
    }
    app.post(DEFINITION)
        .token(token())
        .form([("control_id", id), ("kind", "condition"), ("name", "All")])
        .await
        .assert_status(400)
        .assert_exact_json(json!({"error":"invalid_lookup"}));
    app.post(DEFINITION)
        .token(token())
        .json(json!({"control_id":id,"kind":"condition","name":"灯".repeat(100)}))
        .await
        .assert_status(404)
        .assert_exact_json(json!({"error":"definition_not_found"}));
}

#[laravel::test(app = configured)]
async fn discovery_returns_a_complete_experiment_including_empty_and_retired_entries(app: Application) {
    let id = create_control(&app, "Straße Nord").await;
    create_control(&app, "Other").await;
    let path = format!("/controls/{id}");
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let condition = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    let variant = page.prop("variants.0.id").unwrap();
    let query = json!({"name":" STRASSE\u{2003} nord "});
    let mut expected = json!({
        "control":{"id":id,"name":"Straße Nord","archived":false},
        "models":[],
        "conditions":[{"id":condition,"name":"All","archived":false}],
        "variants":[{"id":variant,"name":"Default","archived":false}]
    });
    app.post(EXPERIMENT)
        .token(token())
        .json(&query)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_exact_json(&expected);
    for name in ["Sunset", "Timer"] {
        app.post(format!("{path}/models"))
            .json(json!({"name":name,"description":"Synthetic"}))
            .await
            .assert_redirect();
    }
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let sunset = page.prop("models.0.id").unwrap().as_str().unwrap();
    for target in [
        format!("{path}/models/{sunset}"),
        format!("{path}/conditions/{condition}"),
        path,
    ] {
        app.put(format!("{target}/archive")).await.assert_redirect();
    }
    expected["control"]["archived"] = json!(true);
    expected["conditions"][0]["archived"] = json!(true);
    expected["models"] = json!([
        {"id":sunset,"name":"Sunset","archived":true},
        {"id":page.prop("models.1.id"),"name":"Timer","archived":false}
    ]);
    app.post(EXPERIMENT)
        .token(token())
        .json(query)
        .await
        .assert_ok()
        .assert_exact_json(expected);
}

#[laravel::test(app = configured)]
async fn discovery_follows_renames_without_crossing_scope(app: Application) {
    let id = create_control(&app, "Lighting").await;
    let other = create_control(&app, "Shades").await;
    let path = format!("/controls/{id}");
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let original = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    app.put(format!("{path}/conditions/{original}"))
        .json(json!({"name":"Evening","revision":1}))
        .await
        .assert_redirect();
    for (parent, kind, name) in [
        (id.as_str(), "condition", "All"),
        (&other, "condition", "Evening"),
        (&id, "model", "Evening"),
        (&id, "evaluation_variant", "Evening"),
        (original, "condition", "Evening"),
    ] {
        app.post(DEFINITION)
            .token(token())
            .json(json!({"control_id":parent,"kind":kind,"name":name}))
            .await
            .assert_status(404)
            .assert_exact_json(json!({"error":"definition_not_found"}));
    }
    app.post(format!("{path}/conditions"))
        .json(json!({"name":"All"}))
        .await
        .assert_redirect();
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let replacement = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    assert_ne!(original, replacement);
    for (name, entry) in [("All", replacement), ("Evening", original)] {
        app.post(DEFINITION)
            .token(token())
            .json(json!({"control_id":id,"kind":"condition","name":name}))
            .await
            .assert_ok()
            .assert_exact_json(json!({"id":entry,"name":name,"archived":false,"control_archived":false}));
    }
    app.put(&path)
        .json(json!({"name":"Former","revision":1}))
        .await
        .assert_redirect();
    app.post(EXPERIMENT)
        .token(token())
        .json(json!({"name":"Lighting"}))
        .await
        .assert_status(404)
        .assert_exact_json(json!({"error":"control_not_found"}));
    let current = create_control(&app, "Lighting").await;
    for (name, holder) in [("Former", id), ("Lighting", current)] {
        app.post(EXPERIMENT)
            .token(token())
            .json(json!({"name":name}))
            .await
            .assert_ok()
            .assert_json_path("control.id", holder);
    }
}

#[laravel::test(app = configured)]
async fn discovery_keeps_evidence_flags_and_totals_private(app: Application) {
    let control = create_control(&app, "Lighting").await;
    let path = format!("/controls/{control}");
    app.post(format!("{path}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
    let model = id("models.0.id");
    let condition = id("conditions.0.id");
    let variant = id("variants.0.id");
    laravel::db::query!(
        "INSERT INTO combination_totals
        (control_id, model_id, condition_id, variant_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable)
        VALUES ({control}, {model}, {condition}, {variant}, 1500, 2500, 3, 4)"
    )
    .statement()
    .await
    .unwrap();

    app.get(&path)
        .await
        .assert_inertia()
        .equals("control.hasEvidence", true)
        .equals("models.0.hasEvidence", true)
        .equals("conditions.0.hasEvidence", true)
        .equals("variants.0.hasEvidence", true);

    for (kind, name, entry) in [
        ("model", "Timer", model),
        ("condition", "All", condition),
        ("evaluation_variant", "Default", variant),
    ] {
        app.post(DEFINITION)
            .token(token())
            .json(json!({"control_id":control,"kind":kind,"name":name}))
            .await
            .assert_ok()
            .assert_exact_json(json!({"id":entry,"name":name,"archived":false,"control_archived":false}));
    }
    app.post(EXPERIMENT)
        .token(token())
        .json(json!({"name":"Lighting"}))
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "control":{"id":control,"name":"Lighting","archived":false},
            "models":[{"id":model,"name":"Timer","archived":false}],
            "conditions":[{"id":condition,"name":"All","archived":false}],
            "variants":[{"id":variant,"name":"Default","archived":false}]
        }));
}

#[path = "discovery/openapi.rs"]
mod openapi;
