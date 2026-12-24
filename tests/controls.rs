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
        .equals(
            "conditions",
            json!([{"id": condition, "name": "All", "revision": 1, "archived": false, "hasEvidence": false}]),
        )
        .equals(
            "variants",
            json!([{"id": variant, "name": "Default", "revision": 1, "archived": false, "hasEvidence": false}]),
        );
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
            assert!(entry["id"].is_string());
            assert_eq!(
                entry,
                &json!({"id": entry["id"], "name": format!("{prefix} X"), "description": description, "revision": 1, "archived": false, "hasEvidence": false})
            );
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

#[laravel::test]
async fn control_edits_keep_identity_and_release_the_former_name(app: Application) {
    let path = create_control(&app, "Porch").await;
    for name in [" PORCH ", " Side   gate "] {
        let detail = app.get(&path).await;
        let page = detail.assert_inertia();
        app.put(&path)
            .json(json!({"name": name, "description": "Synthetic", "revision": page.prop("control.revision")}))
            .await
            .assert_redirect_to(&path);
    }
    let replacement = create_control(&app, "porch").await;
    assert_ne!(replacement, path);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("control.id", path.rsplit('/').next().unwrap())
        .equals("control.name", "Side gate")
        .equals("control.description", "Synthetic");
}

#[laravel::test]
async fn simultaneous_edits_cannot_overwrite_the_winner(app: Application) {
    let path = create_control(&app, "Porch").await;
    let first = app.get(&path).await;
    let second = app.get(&path).await;
    let (a, b) = tokio::join!(
        app.put(&path)
            .with_cookies_from(&first)
            .json(json!({"name":"Gate", "revision":first.assert_inertia().prop("control.revision")})),
        app.put(&path)
            .with_cookies_from(&second)
            .json(json!({"name":"Hall", "revision":second.assert_inertia().prop("control.revision")}))
    );
    let (winner, loser, saved) = if a.header("location").is_some() {
        (a, b, "Gate")
    } else {
        (b, a, "Hall")
    };
    winner.assert_redirect_to(&path);
    loser.assert_unprocessable().assert_invalid(&["revision"]);
    app.get(&path).await.assert_inertia().equals("control.name", saved);
}

#[laravel::test]
async fn competing_edits_cannot_claim_the_same_name_or_partially_save(app: Application) {
    let porch = create_control(&app, "Porch").await;
    let hall = create_control(&app, "Hall").await;
    let first = app.get(&porch).await;
    let second = app.get(&hall).await;
    let (a, b) = tokio::join!(
        app.put(&porch).with_cookies_from(&first).json(json!({
            "name":"Straße Nord", "description":"First", "revision":first.assert_inertia().prop("control.revision")
        })),
        app.put(&hall).with_cookies_from(&second).json(json!({
            "name":" STRASSE  Nord ", "description":"Second", "revision":second.assert_inertia().prop("control.revision")
        }))
    );
    let (winner, loser, unchanged, original) = if a.header("location").is_some() {
        (a, b, hall, "Hall")
    } else {
        (b, a, porch, "Porch")
    };
    winner.assert_redirect_contains("/controls/");
    loser.assert_unprocessable().assert_invalid(&["name"]);
    app.get(&unchanged)
        .await
        .assert_inertia()
        .equals("control.name", original)
        .equals("control.description", json!(null));
}

#[laravel::test]
async fn definition_edits_preserve_identity_ownership_and_draft_freshness(app: Application) {
    let path = create_control(&app, "Porch").await;
    let other = create_control(&app, "Gate").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Sunset"}))
        .await
        .assert_redirect_to(&path);
    for (group, original) in [("models", "Sunset"), ("conditions", "All"), ("variants", "Default")] {
        let detail = app.get(&path).await;
        let page = detail.assert_inertia();
        let entry = page.prop(&format!("{group}.0")).unwrap();
        let id = entry["id"].as_str().unwrap();
        let url = format!("{path}/{group}/{id}");
        let draft = json!({"name":"Zebra", "description":"Synthetic", "revision":entry["revision"]});
        app.put(format!("{other}/{group}/{id}"))
            .json(&draft)
            .await
            .assert_not_found();
        app.put(&url).json(&draft).await.assert_redirect_to(&path);
        app.put(&url)
            .json(json!({"name":"Stale", "revision":entry["revision"]}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["revision"]);
        let current = app.get(&path).await;
        app.post(format!("{path}/{group}"))
            .with_cookies_from(&current)
            .json(json!({"name":original}))
            .await
            .assert_redirect_to(&path);
        let refreshed = app.get(&path).await;
        let latest = refreshed.assert_inertia();
        latest
            .equals(&format!("{group}.1.id"), id)
            .equals(&format!("{group}.1.name"), "Zebra")
            .equals(&format!("{group}.1.description"), "Synthetic");
        assert_ne!(latest.prop(&format!("{group}.0.id")), Some(&entry["id"]));
        app.put(&url)
            .json(json!({"name":original,"revision":latest.prop(&format!("{group}.1.revision"))}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["name"]);
    }
}

#[laravel::test]
async fn direct_edits_require_a_revision_and_valid_metadata(app: Application) {
    let path = create_control(&app, "Porch").await;
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let id = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    for url in [&path, &format!("{path}/conditions/{id}")] {
        for (field, draft) in [
            ("revision", json!({"name":"Missing"})),
            ("name", json!({"revision":1,"name":"  "})),
            ("name", json!({"revision":1,"name":"界".repeat(101)})),
            (
                "description",
                json!({"revision":1,"name":"Valid","description":"界".repeat(2001)}),
            ),
        ] {
            app.put(url)
                .json(draft)
                .await
                .assert_unprocessable()
                .assert_invalid(&[field]);
        }
    }
    app.get(&path)
        .await
        .assert_inertia()
        .equals("control.name", "Porch")
        .equals("conditions.0.name", "All");
}

#[laravel::test]
async fn archive_transitions_invalidate_edits_and_definition_confirmations_once(app: Application) {
    let path = create_control(&app, "Gate").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    for (key, group) in [
        ("control", None),
        ("models.0", Some("models")),
        ("conditions.0", Some("conditions")),
        ("variants.0", Some("variants")),
    ] {
        let id = page.prop(&format!("{key}.id")).unwrap().as_str().unwrap();
        let url = group.map_or_else(|| path.clone(), |group| format!("{path}/{group}/{id}"));
        let archive = format!("{url}/archive");
        for revision in [1, 2] {
            let (first, repeat) = if revision == 1 {
                tokio::join!(app.put(&archive), app.put(&archive))
            } else {
                tokio::join!(app.delete(&archive), app.delete(&archive))
            };
            first.assert_redirect_to(&path);
            repeat.assert_redirect_to(&path);
            app.put(&url)
                .json(json!({"name":"Stale", "revision":revision}))
                .await
                .assert_unprocessable()
                .assert_invalid(&["revision"]);
            if group.is_some() {
                app.delete(&url)
                    .json(json!({"confirmed":true,"id":id,"revision":revision}))
                    .await
                    .assert_unprocessable()
                    .assert_invalid(&["revision"]);
            }
            app.get(&path)
                .await
                .assert_inertia()
                .equals(&format!("{key}.revision"), revision + 1)
                .equals(
                    "status",
                    match (revision, group) {
                        (1, None) => "Archived",
                        (1, Some(_)) => "Incomplete",
                        _ => "Ready",
                    },
                );
        }
    }
}

#[laravel::test]
async fn archived_metadata_edits_reject_stale_drafts_without_reactivating_entries(app: Application) {
    let path = create_control(&app, "Gate").await;
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let id = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    let condition = format!("{path}/conditions/{id}");
    app.put(format!("{path}/archive")).await.assert_redirect();
    app.put(format!("{condition}/archive")).await.assert_redirect();
    for url in [&path, &condition] {
        app.put(url)
            .json(json!({"name":"Revised", "revision":2}))
            .await
            .assert_redirect_to(&path);
        app.put(url)
            .json(json!({"name":"Stale", "revision":2}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["revision"]);
    }
    app.get(&path)
        .await
        .assert_inertia()
        .equals("control.name", "Revised")
        .equals("status", "Archived")
        .equals("conditions.0.id", id)
        .equals("conditions.0.name", "Revised")
        .equals("conditions.0.archived", true);
}

#[laravel::test]
async fn evidence_protects_only_the_combination_and_its_control(app: Application) {
    let path = create_control(&app, "Gate").await;
    let other = create_control(&app, "Porch").await;
    for (group, name) in [
        ("models", "Dusk"),
        ("models", "Timer"),
        ("conditions", "Weekend"),
        ("variants", "Strict"),
    ] {
        app.post(format!("{path}/{group}"))
            .json(json!({"name":name}))
            .await
            .assert_redirect();
    }
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    page.equals("control.hasEvidence", false)
        .equals("models.0.hasEvidence", false)
        .equals("conditions.0.hasEvidence", false)
        .equals("variants.0.hasEvidence", false);
    let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
    let control = id("control.id");
    let model = id("models.0.id");
    let condition = id("conditions.0.id");
    let variant = id("variants.0.id");
    for (acceptable, unacceptable, to_acceptable, to_unacceptable) in [
        (1200, 3400, 5, 7),
        (1, 0, 0, 0),
        (0, 1, 0, 0),
        (0, 0, 1, 0),
        (0, 0, 0, 1),
        (0, 0, 0, 0),
    ] {
        laravel::db::query!("INSERT OR REPLACE INTO combination_totals
            (control_id, model_id, condition_id, variant_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable)
            VALUES ({control}, {model}, {condition}, {variant}, {acceptable}, {unacceptable}, {to_acceptable}, {to_unacceptable})")
            .statement().await.unwrap();
        if acceptable > 0 && unacceptable > 0 {
            app.get(&path)
                .await
                .assert_inertia()
                .equals("control.hasEvidence", true)
                .equals("models.0.hasEvidence", true)
                .equals("conditions.0.hasEvidence", true)
                .equals("variants.0.hasEvidence", true);
            for target in [
                path.clone(),
                format!("{path}/models/{model}"),
                format!("{path}/conditions/{condition}"),
                format!("{path}/variants/{variant}"),
            ] {
                app.put(format!("{target}/archive")).await.assert_redirect();
                app.put(&target)
                    .json(json!({"name":"Corrected","revision":2}))
                    .await
                    .assert_redirect();
            }
            app.get(&path)
                .await
                .assert_inertia()
                .equals("status", "Archived")
                .equals("models.0.archived", true)
                .equals("conditions.0.archived", true)
                .equals("variants.0.archived", true);
        }
        let protected = (acceptable, unacceptable, to_acceptable, to_unacceptable) != (0, 0, 0, 0);
        app.get("/")
            .await
            .assert_inertia()
            .equals("controls.0.hasEvidence", protected)
            .equals("controls.1.hasEvidence", false);
        app.get(&other)
            .await
            .assert_inertia()
            .equals("control.hasEvidence", false);
        let detail = app.get(&path).await;
        let current = detail.assert_inertia();
        current.equals("control.hasEvidence", protected);
        for group in ["models", "conditions", "variants"] {
            current
                .equals(&format!("{group}.0.hasEvidence"), protected)
                .equals(&format!("{group}.1.hasEvidence"), false);
        }
    }
    app.put(format!("{path}/models/{model}"))
        .json(json!({"name":"New strategy","revision":3}))
        .await
        .assert_redirect_to(&path);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("models.0.name", "New strategy")
        .equals("models.0.hasEvidence", false);
}

#[laravel::test]
async fn shared_definitions_keep_evidence_protection_when_one_combination_is_cleared(app: Application) {
    let path = create_control(&app, "Gate").await;
    for name in ["Dusk", "Timer"] {
        app.post(format!("{path}/models"))
            .json(json!({"name":name}))
            .await
            .assert_redirect();
    }
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
    let control = id("control.id");
    let dusk = id("models.0.id");
    let timer = id("models.1.id");
    let condition = id("conditions.0.id");
    let variant = id("variants.0.id");
    laravel::db::query!(
        "INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, acceptable_ms)
         VALUES ({control}, {dusk}, {condition}, {variant}, 1), ({control}, {timer}, {condition}, {variant}, 2)"
    )
    .statement()
    .await
    .unwrap();
    app.get(&path)
        .await
        .assert_inertia()
        .equals("models.0.hasEvidence", true)
        .equals("models.1.hasEvidence", true);

    app.put(format!("{path}/models/{dusk}/archive")).await.assert_redirect();
    for (group, id, revision) in [
        ("models", dusk, 2),
        ("conditions", condition, 1),
        ("variants", variant, 1),
    ] {
        app.delete(format!("{path}/{group}/{id}"))
            .with_cookies_from(&detail)
            .json(json!({"confirmed":true,"id":id,"revision":revision}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["confirmed"]);
    }
    app.get(&path)
        .await
        .assert_inertia()
        .equals("models.0.archived", true)
        .equals("models.0.hasEvidence", true)
        .equals("models.1.hasEvidence", true);

    laravel::db::query!("UPDATE combination_totals SET acceptable_ms = 0 WHERE model_id = {dusk}")
        .statement()
        .await
        .unwrap();
    app.get(&path)
        .await
        .assert_inertia()
        .equals("control.hasEvidence", true)
        .equals("models.0.hasEvidence", false)
        .equals("models.1.hasEvidence", true)
        .equals("conditions.0.hasEvidence", true)
        .equals("variants.0.hasEvidence", true);
    app.delete(format!("{path}/models/{dusk}"))
        .json(json!({"confirmed":true,"id":dusk,"revision":2}))
        .await
        .assert_redirect_to(&path);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("models.0.id", timer)
        .equals("models.0.hasEvidence", true)
        .equals("conditions.0.hasEvidence", true)
        .equals("variants.0.hasEvidence", true);
}

#[laravel::test]
async fn deleting_definitions_retires_ids_and_leaves_defaults_missing(app: Application) {
    let path = create_control(&app, "Gate").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    page.equals("status", "Ready");
    for group in ["models", "conditions", "variants"] {
        let entry = page.prop(&format!("{group}.0")).unwrap();
        let url = format!("{path}/{group}/{}", entry["id"].as_str().unwrap());
        let revision = if group == "conditions" {
            app.put(format!("{url}/archive")).await.assert_redirect();
            2
        } else {
            1
        };
        app.delete(&url)
            .json(json!({"confirmed":true,"id":entry["id"],"revision":revision}))
            .await
            .assert_redirect_to(&path);
    }
    app.get("/")
        .await
        .assert_inertia()
        .equals("controls.0.status", "Incomplete")
        .equals("controls.0.models", 0)
        .equals("controls.0.conditions", 0)
        .equals("controls.0.variants", 0);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("missing", json!(["model", "condition", "evaluation variant"]))
        .equals("models", json!([]))
        .equals("conditions", json!([]))
        .equals("variants", json!([]));
    app.post(format!("{path}/variants"))
        .json(json!({"name":"Default"}))
        .await
        .assert_redirect();
    let old = page.prop("variants.0.id").unwrap();
    app.delete(format!("{path}/variants/{}", old.as_str().unwrap()))
        .json(json!({"confirmed":true,"id":old,"revision":1}))
        .await
        .assert_not_found();
    let refreshed = app.get(&path).await;
    let current = refreshed.assert_inertia();
    current.equals("variants.0.name", "Default");
    assert_ne!(current.prop("variants.0.id"), Some(old));
}

#[laravel::test]
async fn deleting_definitions_rejects_entries_owned_by_another_control(app: Application) {
    let path = create_control(&app, "Gate").await;
    let other = create_control(&app, "Porch").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    for group in ["models", "conditions", "variants"] {
        let entry = page.prop(&format!("{group}.0")).unwrap();
        app.delete(format!("{other}/{group}/{}", entry["id"].as_str().unwrap()))
            .json(json!({"confirmed":true,"id":entry["id"],"revision":entry["revision"]}))
            .await
            .assert_not_found();
        app.get(&path)
            .await
            .assert_inertia()
            .equals(group, page.prop(group).unwrap());
    }
}

#[laravel::test]
async fn deleting_definitions_requires_confirmation_for_the_current_revision(app: Application) {
    let path = create_control(&app, "Gate").await;
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let id = page.prop("conditions.0.id").unwrap().as_str().unwrap();
    let url = format!("{path}/conditions/{id}");
    let confirmation = json!({"confirmed":true,"id":id,"revision":1});
    for (invalid, field) in [
        (json!({"id":id,"revision":1}), "confirmed"),
        (json!({"confirmed":false,"id":id,"revision":1}), "confirmed"),
        (
            json!({"confirmed":true,"id":page.prop("variants.0.id"),"revision":1}),
            "confirmed",
        ),
        (json!({"confirmed":true,"revision":1}), "id"),
        (json!({"confirmed":true,"id":id}), "revision"),
    ] {
        app.delete(&url)
            .json(invalid)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.get(&path)
        .await
        .assert_inertia()
        .equals("conditions", page.prop("conditions").unwrap());
    app.put(&url)
        .json(json!({"name":"Weekday","revision":1}))
        .await
        .assert_redirect();
    app.delete(&url)
        .with_cookies_from(&detail)
        .json(&confirmation)
        .await
        .assert_unprocessable()
        .assert_invalid(&["revision"]);
    app.get(&path)
        .await
        .assert_inertia()
        .equals("conditions.0.name", "Weekday");
    app.delete(&url)
        .json(json!({"confirmed":true,"id":id,"revision":2}))
        .await
        .assert_redirect_to(&path);
}

#[laravel::test]
async fn concurrent_rename_and_deletion_cannot_both_succeed(app: Application) {
    let path = create_control(&app, "Gate").await;
    let first = app.get(&path).await;
    let second = app.get(&path).await;
    let page = first.assert_inertia();
    let id = page.prop("variants.0.id").unwrap().as_str().unwrap();
    let url = format!("{path}/variants/{id}");
    let (rename, delete) = tokio::join!(
        app.put(&url)
            .with_cookies_from(&first)
            .json(json!({"name":"Strict","revision":1})),
        app.delete(&url)
            .with_cookies_from(&second)
            .json(json!({"confirmed":true,"id":id,"revision":1}))
    );
    if rename.header("location").is_some() {
        rename.assert_redirect_to(&path);
        delete.assert_unprocessable().assert_invalid(&["revision"]);
        app.get(&path)
            .await
            .assert_inertia()
            .equals("variants.0.name", "Strict");
    } else {
        delete.assert_redirect_to(&path);
        assert!(matches!(rename.status().as_u16(), 404 | 422));
        app.get(&path).await.assert_inertia().equals("variants", json!([]));
    }
}

#[laravel::test]
async fn control_deletion_requires_the_typed_name_and_reviewed_impact(app: Application) {
    let path = create_control(&app, "Porch").await;
    let other = create_control(&app, "Gate").await;
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let impact = page.prop("impact").unwrap();
    for (body, fields) in [
        (json!({}), &["name", "impact"][..]),
        (json!({"name":"Porch"}), &["impact"]),
        (json!({"impact":impact}), &["name"]),
        (json!({"name":"porch","impact":impact}), &["name"]),
        (json!({"name":"Porch","impact":"invalid"}), &["impact"]),
    ] {
        app.delete(&path)
            .json(body)
            .await
            .assert_unprocessable()
            .assert_invalid(fields);
        app.get(&path).await.assert_inertia().equals("impact", impact);
    }
    app.delete(&other)
        .json(json!({"name":"Gate","impact":impact}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["impact"]);
    app.delete(&path)
        .json(json!({"name":"Porch","impact":impact}))
        .await
        .assert_redirect_to("/");
    app.get(&path).await.assert_not_found();
    app.get(&other).await.assert_inertia().equals("control.name", "Gate");
    let replacement = create_control(&app, "Porch").await;
    assert_ne!(replacement, path);
    let new_detail = app.get(&replacement).await;
    for field in ["conditions.0.id", "variants.0.id"] {
        assert_ne!(page.prop(field), new_detail.assert_inertia().prop(field));
    }
}

async fn reviewed_deletion(app: &Application, path: &str) -> serde_json::Value {
    let detail = app.get(path).await;
    let page = detail.assert_inertia();
    json!({"name":page.prop("control.name").unwrap(),"impact":page.prop("impact").unwrap()})
}

#[laravel::test]
async fn control_deletion_requires_fresh_review_after_rename_addition_and_replacement(app: Application) {
    let path = create_control(&app, "Gate").await;
    let mut original = reviewed_deletion(&app, &path).await;
    app.put(&path)
        .json(json!({"name":"Porch","revision":1}))
        .await
        .assert_redirect();
    original["name"] = json!("Porch");
    app.delete(&path)
        .json(original)
        .await
        .assert_unprocessable()
        .assert_invalid(&["impact"]);
    let renamed = reviewed_deletion(&app, &path).await;
    let models = format!("{path}/models");
    app.post(&models).json(json!({"name":"Dusk"})).await.assert_redirect();
    app.delete(&path)
        .json(renamed)
        .await
        .assert_unprocessable()
        .assert_invalid(&["impact"]);
    let added = reviewed_deletion(&app, &path).await;
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let old = page.prop("models.0.id").unwrap().as_str().unwrap();
    app.delete(format!("{models}/{old}"))
        .json(json!({"confirmed":true,"id":old,"revision":1}))
        .await
        .assert_redirect_to(&path);
    app.post(&models).json(json!({"name":"Dusk"})).await.assert_redirect();
    app.delete(&path)
        .json(added)
        .await
        .assert_unprocessable()
        .assert_invalid(&["impact"]);
    let detail = app.get(&path).await;
    detail
        .assert_inertia()
        .equals("models.0.name", "Dusk")
        .missing("models.1");
    let refreshed = reviewed_deletion(&app, &path).await;
    app.delete(&path).json(refreshed).await.assert_redirect_to("/");
}

#[laravel::test]
async fn control_deletion_rechecks_archived_evidence_and_allows_cleared_totals(app: Application) {
    let path = create_control(&app, "Gate").await;
    let other = create_control(&app, "Porch").await;
    for target in [&path, &other] {
        app.post(format!("{target}/models"))
            .json(json!({"name":"Dusk"}))
            .await
            .assert_redirect();
        app.put(format!("{target}/archive")).await.assert_redirect();
        let detail = app.get(target).await;
        let page = detail.assert_inertia();
        let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
        let control = id("control.id");
        let model = id("models.0.id");
        let condition = id("conditions.0.id");
        let variant = id("variants.0.id");
        app.put(format!("{target}/models/{model}/archive"))
            .await
            .assert_redirect();
        let review = reviewed_deletion(&app, target).await;
        laravel::db::query!(
            "INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, to_unacceptable)
             VALUES ({control}, {model}, {condition}, {variant}, 1)"
        )
        .statement()
        .await
        .unwrap();
        if target == &path {
            app.delete(target)
                .json(review)
                .await
                .assert_unprocessable()
                .assert_invalid(&["impact"]);
            app.get(target)
                .await
                .assert_inertia()
                .equals("models.0.hasEvidence", true)
                .equals("conditions.0.id", condition)
                .equals("variants.0.id", variant);
            laravel::db::query!("UPDATE combination_totals SET to_unacceptable = 0 WHERE control_id = {control}")
                .statement()
                .await
                .unwrap();
        }
    }
    let review = reviewed_deletion(&app, &path).await;
    let submit = || app.delete(&path).json(review.clone());
    let (first, second) = tokio::join!(submit(), submit());
    let (winner, loser) = if first.header("location").is_some() {
        (first, second)
    } else {
        (second, first)
    };
    winner.assert_redirect_to("/");
    loser.assert_not_found();
    app.get(&path).await.assert_not_found();
    app.get(&other)
        .await
        .assert_inertia()
        .equals("models.0.hasEvidence", true)
        .equals("status", "Archived");
}

fn shared_database() -> Application {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("controls.sqlite");
    app::testing::configure_without_transaction()
        .with_env("DATABASE_URL", format!("sqlite://{}?mode=rwc", path.display()))
        .with_services(move |services| {
            services.instance(directory);
        })
        .create()
}

#[laravel::test(app = shared_database)]
async fn adding_to_a_control_deleted_after_binding_returns_not_found(app: Application) {
    use app::models::Control;
    use laravel::db;
    use laravel::model::create;
    use tokio::sync::Notify;

    app.command("migrate --force").await.assert_successful();
    for group in ["models", "conditions", "variants"] {
        let path = create_control(&app, group).await;
        let id = path.rsplit('/').next().unwrap().parse::<laravel::str::Uuid>().unwrap();
        let control = Control::find_or_fail(id).await.unwrap();
        let locked = Notify::new();
        let bound = std::sync::Arc::new(Notify::new());
        let writer = db::transaction(async |_| {
            // Hold the writer lock until another connection has read the original control.
            let signal = bound.clone();
            db::listen(move |query| {
                if query.sql.to_lowercase().starts_with("select") && query.sql.contains("controls") {
                    signal.notify_one();
                }
            });
            locked.notify_one();
            tokio::time::timeout(std::time::Duration::from_secs(5), bound.notified())
                .await
                .unwrap();
            control.conditions().delete().await?;
            control.variants().delete().await?;
            control.delete().await?;
            create!(Control {
                name: group,
                name_key: group
            })
            .await
        });
        let add = async {
            locked.notified().await;
            app.post(format!("{path}/{group}")).json(json!({"name":"Sunset"})).await
        };
        let (replacement, response) = tokio::join!(writer, add);
        let replacement = format!("/controls/{}", replacement.unwrap().id);
        response.assert_not_found();
        assert_ne!(replacement, path);
        app.post(format!("{path}/{group}"))
            .json(json!({"name":"Sunset"}))
            .await
            .assert_not_found();
        app.get(&replacement)
            .await
            .assert_inertia()
            .equals("models", json!([]))
            .equals("conditions", json!([]))
            .equals("variants", json!([]));
    }
}
