mod control_fixtures;

use control_fixtures::{create_control, reviewed_deletion};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn fresh_installation_has_no_demo_or_controls(app: Application) {
    app.get("/comparison").await.assert_not_found();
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
async fn unicode_whitespace_alone_is_rejected_on_creation_and_edit(app: Application) {
    let path = create_control(&app, "Porch").await;
    app.post(format!("{path}/models"))
        .json(json!({"name":"Sunset"}))
        .await
        .assert_redirect_to(&path);
    let detail = app.get(&path).await;
    let page = detail.assert_inertia();
    let mut routes = vec![("/controls".to_owned(), path.clone())];
    for group in ["models", "conditions", "variants"] {
        let id = page.prop(&format!("{group}.0.id")).unwrap().as_str().unwrap();
        routes.push((format!("{path}/{group}"), format!("{path}/{group}/{id}")));
    }
    for (create, edit) in routes {
        for name in ["\u{2003}", "\u{00a0}", "\u{00a0}\t", "\u{2003}\u{00a0}"] {
            app.post(&create)
                .json(json!({"name":name}))
                .await
                .assert_unprocessable()
                .assert_invalid_messages(&[("name", "required")]);
            app.put(&edit)
                .json(json!({"name":name,"revision":1}))
                .await
                .assert_unprocessable()
                .assert_invalid_messages(&[("name", "required")]);
        }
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
        let response = app.get(format!("{path}/evidence")).await;
        let inspection = response.assert_inertia();
        inspection.component("Controls/Evidence");
        inspection
            .equals("models.1.id", id("models.1.id"))
            .equals("conditions.1.id", id("conditions.1.id"))
            .equals("variants.1.id", id("variants.1.id"));
        app.get(format!("{other}/evidence"))
            .await
            .assert_inertia()
            .equals("rows", json!([]));
        if (acceptable, unacceptable, to_acceptable, to_unacceptable) == (0, 0, 0, 0) {
            inspection.equals("rows", json!([]));
        } else {
            inspection
                .equals("rows.0.modelId", model)
                .equals("rows.0.conditionId", condition)
                .equals("rows.0.variantId", variant)
                .equals("rows.0.acceptableMs", acceptable.to_string())
                .equals("rows.0.unacceptableMs", unacceptable.to_string())
                .equals("rows.0.toAcceptable", to_acceptable.to_string())
                .equals("rows.0.toUnacceptable", to_unacceptable.to_string());
        }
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

    let evidence = format!("{path}/evidence");
    let review = app.get(&evidence).await;
    let mut reset = review.assert_inertia().prop("rows.0").unwrap().clone();
    app.delete(&evidence)
        .json(reset.clone())
        .await
        .assert_unprocessable()
        .assert_invalid(&["confirmed"]);
    laravel::db::query!("UPDATE combination_totals SET acceptable_ms = 7 WHERE model_id = {timer}")
        .statement()
        .await
        .unwrap();
    reset["confirmed"] = json!(true);
    app.delete(&evidence).json(reset).await.assert_redirect();
    app.get(&evidence)
        .await
        .assert_inertia()
        .equals("rows.0.model", "Timer")
        .equals("rows.0.acceptableMs", "7");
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

#[laravel::test]
async fn control_deletion_requires_fresh_review_after_rename_addition_and_replacement(app: Application) {
    let path = create_control(&app, "Gate").await;
    let mut original = reviewed_deletion(&app.get(&path).await);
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
    let renamed = reviewed_deletion(&app.get(&path).await);
    let models = format!("{path}/models");
    app.post(&models).json(json!({"name":"Dusk"})).await.assert_redirect();
    app.delete(&path)
        .json(renamed)
        .await
        .assert_unprocessable()
        .assert_invalid(&["impact"]);
    let added = reviewed_deletion(&app.get(&path).await);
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
    let refreshed = reviewed_deletion(&app.get(&path).await);
    app.delete(&path).json(refreshed).await.assert_redirect_to("/");
}
