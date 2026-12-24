use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn comparison_leaves_the_collection_empty(app: Application) {
    app.get("/comparison").await.assert_ok();
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Controls/Index")
        .equals("controls", json!([]));
}

#[laravel::test]
async fn a_second_browser_can_reopen_the_same_incomplete_experiment(app: Application) {
    let response = app
        .post("/controls")
        .form([("name", "Porch"), ("description", "Synthetic lighting")])
        .await;
    response.assert_redirect_contains("/controls/");
    let home = app.get("/").await;
    let summary = home.assert_inertia();
    summary
        .equals("controls.0.name", "Porch")
        .equals("controls.0.status", "Incomplete")
        .equals("controls.0.models", 0)
        .equals("controls.0.conditions", 1)
        .equals("controls.0.variants", 1);
    let id = summary.prop("controls.0.id").unwrap().as_str().unwrap();
    let path = format!("/controls/{id}");
    response.assert_redirect_to(&path);
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    page.component("Controls/Show")
        .equals("control.id", id)
        .equals("control.description", "Synthetic lighting")
        .equals("models", json!([]))
        .equals("conditions.0.name", "All")
        .equals("variants.0.name", "Default");
    let condition = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    let variant = page.prop("variants.0.id").unwrap().as_str().unwrap();
    assert_ne!(condition, variant);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("conditions", json!([{"id": condition, "name": "All","archived":false}]))
        .equals("variants", json!([{"id": variant, "name": "Default","archived":false}]));
    app.get("/controls/missing").await.assert_not_found();
}

#[laravel::test]
async fn metadata_limits_count_unicode_characters_after_name_spacing(app: Application) {
    for (body, field) in [
        (json!({"name":" \u{2003}\t"}), "name"),
        (json!({"name":"🟢".repeat(101)}), "name"),
        (json!({"name":"Porch","description":"灯".repeat(2001)}), "description"),
    ] {
        app.post("/controls")
            .json(body)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.get("/").await.assert_inertia().equals("controls", json!([]));
    let prefix = "🟢".repeat(98);
    let description = "灯".repeat(2000);
    app.post("/controls")
        .json(json!({"name":format!(" {prefix}\u{2003}  X "),"description":description}))
        .await
        .assert_redirect();
    let home = app.get("/").await;
    let summary = home.assert_inertia();
    summary.equals("controls.0.name", format!("{prefix} X"));
    let id = summary.prop("controls.0.id").unwrap().as_str().unwrap();
    app.get(format!("/controls/{id}"))
        .await
        .assert_inertia()
        .equals("control.description", description);
}

#[laravel::test]
async fn concurrent_unicode_equivalents_create_one_control(app: Application) {
    let app = &app;
    let submit = |name: &'static str| async move { app.post("/controls").json(json!({"name":name})).await };
    let (first, second) = tokio::join!(submit("Straße  Nord"), submit(" STRASSE\u{a0}Nord "));
    let (winner, loser) = if first.header("location").is_some() {
        (first, second)
    } else {
        (second, first)
    };
    winner.assert_redirect_contains("/controls/");
    loser.assert_unprocessable().assert_invalid(&["name"]);
    app.get("/")
        .await
        .assert_inertia()
        .has("controls.0")
        .missing("controls.1");
}

async fn create_control(app: &Application, name: &str) -> String {
    let response = app.post("/controls").json(json!({"name":name})).await;
    response.assert_redirect_contains("/controls/");
    response.header("location").unwrap().to_owned()
}

#[laravel::test]
async fn adding_a_strategy_makes_the_default_experiment_ready(app: Application) {
    let path = create_control(&app, "Porch").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Sunset", "description":"Synthetic strategy"}))
        .await
        .assert_redirect_to(&path);
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    page.equals("models.0.name", "Sunset")
        .equals("models.0.description", "Synthetic strategy")
        .equals("status", "Ready")
        .equals("missing", json!([]));
    let id = page.prop("models.0.id").unwrap().as_str().unwrap();
    app.post(format!("{path}/models"))
        .json(json!({"name":"Sunset minus 15 minutes"}))
        .await
        .assert_redirect_to(&path);
    app.get("/")
        .await
        .assert_inertia()
        .equals("controls.0.status", "Ready")
        .equals("controls.0.models", 2)
        .equals("controls.0.missing", json!([]));
    app.get(&path)
        .await
        .assert_inertia()
        .equals("models.0.id", id)
        .equals("models.1.name", "Sunset minus 15 minutes");
}

#[laravel::test]
async fn overlapping_conditions_and_alternative_standards_keep_distinct_identities(app: Application) {
    let path = create_control(&app, "Porch").await;
    for (group, name) in [
        ("conditions", "Weekday"),
        ("conditions", "Rainy"),
        ("variants", "Strict"),
        ("variants", "Relaxed"),
    ] {
        app.post(format!("{path}/{group}"))
            .json(json!({"name":name,"description":"Synthetic"}))
            .await
            .assert_redirect_to(&path);
    }
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    page.equals("missing", json!(["model"]))
        .equals("conditions.0.name", "All")
        .equals("conditions.1.name", "Rainy")
        .equals("conditions.2.name", "Weekday")
        .equals("conditions.1.description", "Synthetic")
        .equals("variants.0.name", "Default")
        .equals("variants.1.name", "Relaxed")
        .equals("variants.2.name", "Strict")
        .equals("variants.2.description", "Synthetic");
    let mut ids = std::collections::HashSet::new();
    let reload = app.get(&path).await;
    for group in ["conditions", "variants"] {
        for index in 0..3 {
            let key = format!("{group}.{index}.id");
            let id = page.prop(&key).unwrap().as_str().unwrap();
            assert!(ids.insert(id));
            reload.assert_inertia().equals(&key, id);
        }
    }
    app.get("/")
        .await
        .assert_inertia()
        .equals("controls.0.conditions", 3)
        .equals("controls.0.variants", 3)
        .equals("controls.0.missing", json!(["model"]));
}

#[laravel::test]
async fn definition_metadata_limits_and_names_are_scoped_by_control_and_type(app: Application) {
    let path = create_control(&app, "Porch").await;
    let other = create_control(&app, "Gate").await;
    let prefix = "🟢".repeat(98);
    let description = "灯".repeat(2000);
    for group in ["models", "conditions", "variants"] {
        let url = format!("{path}/{group}");
        for (body, field) in [
            (json!({"name":" \u{2003}\t"}), "name"),
            (json!({"name":"🟢".repeat(101)}), "name"),
            (json!({"name":"Test","description":"灯".repeat(2001)}), "description"),
        ] {
            app.post(&url)
                .json(body)
                .await
                .assert_unprocessable()
                .assert_invalid(&[field]);
        }
        for parent in [&path, &other] {
            app.post(format!("{parent}/{group}"))
                .json(json!({
                    "name":format!(" {prefix}\u{2003}  X "), "description":description
                }))
                .await
                .assert_redirect_to(parent);
            let detail = app.get(parent).await;
            let page = detail.assert_inertia();
            let entries = page.prop(group).unwrap().as_array().unwrap();
            assert_eq!(entries.len(), if group == "models" { 1 } else { 2 });
            let entry = entries.last().unwrap();
            assert_eq!(entry["name"], format!("{prefix} X"));
            assert_eq!(entry["description"], description);
            assert_eq!(entry.as_object().unwrap().len(), 4);
        }
    }
}

#[laravel::test]
async fn definition_names_include_defaults_and_resist_concurrent_duplicates(app: Application) {
    let path = create_control(&app, "Porch").await;
    for (group, name) in [("conditions", " ALL "), ("variants", "deFAULT")] {
        app.post(format!("{path}/{group}"))
            .json(json!({"name":name}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["name"]);
    }
    for group in ["models", "conditions", "variants"] {
        let url = format!("{path}/{group}");
        let (first, second) = tokio::join!(
            app.post(&url).json(json!({"name":"Straße Nord"})),
            app.post(&url).json(json!({"name":" STRASSE\u{a0}  Nord "}))
        );
        let (winner, loser) = if first.header("location").is_some() {
            (first, second)
        } else {
            (second, first)
        };
        winner.assert_redirect_to(&path);
        loser.assert_unprocessable().assert_invalid(&["name"]);
    }
    app.get("/")
        .await
        .assert_inertia()
        .equals("controls.0.models", 1)
        .equals("controls.0.conditions", 2)
        .equals("controls.0.variants", 2);
}

#[laravel::test]
async fn suspension_overrides_readiness_and_reserves_the_control_name(app: Application) {
    let path = create_control(&app, "Porch").await;
    let archive = format!("{path}/archive");
    app.put(&archive).await.assert_redirect_to(&path);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("status", "Archived")
        .equals("missing", json!(["model"]));
    app.get("/")
        .await
        .assert_inertia()
        .equals("controls.0.status", "Archived");
    app.post("/controls")
        .json(json!({"name":" PORCH "}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);
    app.post(format!("{path}/models"))
        .json(json!({"name":"Sunset"}))
        .await
        .assert_redirect();
    app.get(&path)
        .await
        .assert_inertia()
        .equals("status", "Archived")
        .equals("missing", json!([]));
    app.delete(&archive).await.assert_redirect_to(&path);
    app.get(&path).await.assert_inertia().equals("status", "Ready");
}

#[laravel::test]
async fn archived_definitions_stay_scoped_and_change_independently_during_suspension(app: Application) {
    let path = create_control(&app, "Gate").await;
    let other = create_control(&app, "Porch").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Sunset"}))
        .await
        .assert_redirect();
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let mut archives = vec![];
    for (group, name) in [("models", "Sunset"), ("conditions", "All"), ("variants", "Default")] {
        let key = format!("{group}.0.id");
        let id = page.prop(&key).unwrap().as_str().unwrap();
        let suffix = format!("/{group}/{id}/archive");
        let url = format!("{path}{suffix}");
        app.put(format!("{other}{suffix}")).await.assert_not_found();
        app.get(&path).await.assert_inertia().equals("status", "Ready");
        app.put(&url).await.assert_redirect_to(&path);
        app.delete(format!("{other}{suffix}")).await.assert_not_found();
        app.post(format!("{path}/{group}"))
            .json(json!({"name":name.to_uppercase()}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["name"]);
        app.get(&path)
            .await
            .assert_inertia()
            .equals(&key, id)
            .equals(&format!("{group}.0.archived"), true)
            .equals("status", "Incomplete");
        app.get("/")
            .await
            .assert_inertia()
            .equals(&format!("controls.0.{group}"), 0);
        app.delete(&url).await.assert_redirect_to(&path);
        app.get(&path)
            .await
            .assert_inertia()
            .equals(&key, id)
            .equals("status", "Ready");
        archives.push(url);
    }
    let parent = format!("{path}/archive");
    let (control, model) = tokio::join!(app.put(&parent), app.put(&archives[0]));
    control.assert_redirect();
    model.assert_redirect();
    for url in &archives[1..] {
        app.put(url).await.assert_redirect();
    }
    let missing = json!(["model", "condition", "evaluation variant"]);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("status", "Archived")
        .equals("missing", &missing);
    app.get("/")
        .await
        .assert_inertia()
        .equals("controls.0.status", "Archived")
        .equals("controls.0.missing", &missing);
    app.delete(&archives[1]).await.assert_redirect();
    app.delete(&parent).await.assert_redirect();
    app.get(&path)
        .await
        .assert_inertia()
        .equals("status", "Incomplete")
        .equals("missing", json!(["model", "evaluation variant"]))
        .equals("models.0.archived", true)
        .equals("conditions.0.archived", false)
        .equals("variants.0.archived", true);
}
