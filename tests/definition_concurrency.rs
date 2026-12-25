mod control_fixtures;

use control_fixtures::{create_control, reviewed_deletion};
use laravel::testing::prelude::*;
use serde_json::json;

#[tokio::test]
async fn adding_a_model_after_control_binding_returns_not_found_on_deletion() {
    race_deletion("models").await;
}

#[tokio::test]
async fn adding_a_condition_after_control_binding_returns_not_found_on_deletion() {
    race_deletion("conditions").await;
}

#[tokio::test]
async fn adding_a_variant_after_control_binding_returns_not_found_on_deletion() {
    race_deletion("variants").await;
}

// The competing writer must commit while the HTTP request is in flight.
// Boot a standalone application on a private file, outside Laravel's test transaction.
async fn race_deletion(group: &str) {
    with_clients(async |app, peer| exercise_deletion(app, peer, group).await).await;
}

// Separate application instances own independent connection pools and session stores.
async fn with_clients(test: impl AsyncFnOnce(&Application, &Application)) {
    let directory = tempfile::tempdir().unwrap();
    let client = || {
        app::configure()
            .for_testing(directory.path())
            .with_envs([
                ("DB_CONNECTION", "sqlite"),
                ("DATABASE_URL", "sqlite://controls.sqlite?mode=rwc"),
                ("APP_DEBUG", "false"),
                ("SESSION_DRIVER", "memory"),
            ])
            .create()
    };
    let app = client();
    let peer = client();
    app.scope(async || {
        app.command("migrate --force").await.assert_successful();
        inertia_page(&peer, "/").await.assert_ok();
        test(&app, &peer).await;
    })
    .await;
}

async fn inertia_page(app: &Application, path: &str) -> laravel::testing::TestResponse {
    app.get(path).header("X-Inertia", "true").await
}

async fn exercise_deletion(app: &Application, peer: &Application, group: &str) {
    use app::models::Control;
    use laravel::db;
    use laravel::model::create;
    use tokio::sync::Notify;

    let path = create_control(app, group).await;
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
    inertia_page(peer, &replacement)
        .await
        .assert_inertia()
        .equals("models", json!([]))
        .equals("conditions", json!([]))
        .equals("variants", json!([]));
}

#[tokio::test]
async fn simultaneous_edits_cannot_overwrite_the_winner() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Porch").await;
        let first = inertia_page(app, &path).await;
        let second = inertia_page(peer, &path).await;
        second.assert_ok();
        let (a, b) = tokio::join!(
            app.put(&path)
                .with_cookies_from(&first)
                .json(json!({"name":"Gate", "revision":first.assert_inertia().prop("control.revision")})),
            peer.put(&path)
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
        inertia_page(app, &path)
            .await
            .assert_inertia()
            .equals("control.name", saved);
    })
    .await;
}

#[tokio::test]
async fn concurrent_unicode_equivalents_create_one_control() {
    with_clients(async |app, peer| {
        let submit = |client: &Application, name: &str| client.post("/controls").json(json!({"name":name}));
        let (first, second) = tokio::join!(submit(app, "Straße  Nord"), submit(peer, " STRASSE\u{a0}Nord "));
        let (winner, loser) = if first.header("location").is_some() {
            (first, second)
        } else {
            (second, first)
        };
        winner.assert_redirect_contains("/controls/");
        loser.assert_unprocessable().assert_invalid(&["name"]);
        inertia_page(app, "/")
            .await
            .assert_inertia()
            .has("controls.0")
            .missing("controls.1");
    })
    .await;
}

#[tokio::test]
async fn definition_names_include_defaults_and_resist_concurrent_duplicates() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Porch").await;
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
                peer.post(&url).json(json!({"name":" STRASSE\u{a0}  Nord "}))
            );
            let (winner, loser) = if first.header("location").is_some() {
                (first, second)
            } else {
                (second, first)
            };
            winner.assert_redirect_to(&path);
            loser.assert_unprocessable().assert_invalid(&["name"]);
        }
        inertia_page(app, "/")
            .await
            .assert_inertia()
            .equals("controls.0.models", 1)
            .equals("controls.0.conditions", 2)
            .equals("controls.0.variants", 2);
    })
    .await;
}

#[tokio::test]
async fn archived_definitions_stay_scoped_and_change_independently_during_suspension() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Gate").await;
        let other = create_control(app, "Porch").await;
        app.post(format!("{path}/models"))
            .json(json!({"name":"Sunset"}))
            .await
            .assert_redirect();
        let detail = inertia_page(app, &path).await;
        let page = detail.assert_inertia();
        let mut archives = vec![];
        for (group, name) in [("models", "Sunset"), ("conditions", "All"), ("variants", "Default")] {
            let key = format!("{group}.0.id");
            let id = page.prop(&key).unwrap().as_str().unwrap();
            let suffix = format!("/{group}/{id}/archive");
            let url = format!("{path}{suffix}");
            app.put(format!("{other}{suffix}"))
                .header("X-Inertia", "true")
                .await
                .assert_not_found();
            inertia_page(app, &path)
                .await
                .assert_inertia()
                .equals("status", "Ready");
            app.put(&url).await.assert_redirect_to(&path);
            app.delete(format!("{other}{suffix}"))
                .header("X-Inertia", "true")
                .await
                .assert_not_found();
            app.post(format!("{path}/{group}"))
                .json(json!({"name":name.to_uppercase()}))
                .await
                .assert_unprocessable()
                .assert_invalid(&["name"]);
            inertia_page(app, &path)
                .await
                .assert_inertia()
                .equals(&key, id)
                .equals(&format!("{group}.0.archived"), true)
                .equals("status", "Incomplete");
            inertia_page(app, "/")
                .await
                .assert_inertia()
                .equals(&format!("controls.0.{group}"), 0);
            app.delete(&url).await.assert_redirect_to(&path);
            inertia_page(app, &path)
                .await
                .assert_inertia()
                .equals(&key, id)
                .equals("status", "Ready");
            archives.push(url);
        }
        let parent = format!("{path}/archive");
        let (control, model) = tokio::join!(app.put(&parent), peer.put(&archives[0]));
        control.assert_redirect();
        model.assert_redirect();
        for url in &archives[1..] {
            app.put(url).await.assert_redirect();
        }
        let missing = json!(["model", "condition", "evaluation variant"]);
        inertia_page(app, &path)
            .await
            .assert_inertia()
            .equals("status", "Archived")
            .equals("missing", &missing);
        inertia_page(app, "/")
            .await
            .assert_inertia()
            .equals("controls.0.status", "Archived")
            .equals("controls.0.missing", &missing);
        app.delete(&archives[1]).await.assert_redirect();
        app.delete(&parent).await.assert_redirect();
        inertia_page(app, &path)
            .await
            .assert_inertia()
            .equals("status", "Incomplete")
            .equals("missing", json!(["model", "evaluation variant"]))
            .equals("models.0.archived", true)
            .equals("conditions.0.archived", false)
            .equals("variants.0.archived", true);
    })
    .await;
}

#[tokio::test]
async fn competing_edits_cannot_claim_the_same_name_or_partially_save() {
    with_clients(async |app, peer| {
        let porch = create_control(app, "Porch").await;
        let hall = create_control(app, "Hall").await;
        let first = inertia_page(app, &porch).await;
        let second = inertia_page(peer, &hall).await;
        let (a, b) = tokio::join!(
            app.put(&porch).with_cookies_from(&first).json(json!({
                "name":"Straße Nord", "description":"First",
                "revision":first.assert_inertia().prop("control.revision")
            })),
            peer.put(&hall).with_cookies_from(&second).json(json!({
                "name":" STRASSE  Nord ", "description":"Second",
                "revision":second.assert_inertia().prop("control.revision")
            }))
        );
        let (winner, loser, unchanged, original) = if a.header("location").is_some() {
            (a, b, hall, "Hall")
        } else {
            (b, a, porch, "Porch")
        };
        winner.assert_redirect_contains("/controls/");
        loser.assert_unprocessable().assert_invalid(&["name"]);
        inertia_page(app, &unchanged)
            .await
            .assert_inertia()
            .equals("control.name", original)
            .equals("control.description", json!(null));
    })
    .await;
}

#[tokio::test]
async fn archive_transitions_invalidate_edits_and_definition_confirmations_once() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Gate").await;
        app.post(format!("{path}/models"))
            .json(json!({"name":"Timer"}))
            .await
            .assert_redirect();
        let detail = inertia_page(app, &path).await;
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
                    tokio::join!(app.put(&archive), peer.put(&archive))
                } else {
                    tokio::join!(app.delete(&archive), peer.delete(&archive))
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
                inertia_page(app, &path)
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
    })
    .await;
}

#[tokio::test]
async fn concurrent_rename_and_deletion_cannot_both_succeed() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Gate").await;
        let first = inertia_page(app, &path).await;
        let second = inertia_page(peer, &path).await;
        let page = first.assert_inertia();
        let id = page.prop("variants.0.id").unwrap().as_str().unwrap();
        let url = format!("{path}/variants/{id}");
        let (rename, delete) = tokio::join!(
            app.put(&url)
                .with_cookies_from(&first)
                .json(json!({"name":"Strict","revision":1})),
            peer.delete(&url)
                .with_cookies_from(&second)
                .json(json!({"confirmed":true,"id":id,"revision":1}))
        );
        if rename.header("location").is_some() {
            rename.assert_redirect_to(&path);
            delete.assert_unprocessable().assert_invalid(&["revision"]);
            inertia_page(app, &path)
                .await
                .assert_inertia()
                .equals("variants.0.name", "Strict");
        } else {
            delete.assert_redirect_to(&path);
            assert!(matches!(rename.status().as_u16(), 404 | 422));
            inertia_page(app, &path)
                .await
                .assert_inertia()
                .equals("variants", json!([]));
        }
    })
    .await;
}

#[tokio::test]
async fn control_deletion_rechecks_archived_evidence_and_allows_cleared_totals() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Gate").await;
        let other = create_control(app, "Porch").await;
        for target in [&path, &other] {
            app.post(format!("{target}/models"))
                .json(json!({"name":"Dusk"}))
                .await
                .assert_redirect();
            app.put(format!("{target}/archive")).await.assert_redirect();
            let detail = inertia_page(app, target).await;
            let page = detail.assert_inertia();
            let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
            let control = id("control.id");
            let model = id("models.0.id");
            let condition = id("conditions.0.id");
            let variant = id("variants.0.id");
            app.put(format!("{target}/models/{model}/archive"))
                .await
                .assert_redirect();
            let review = reviewed_deletion(&inertia_page(app, target).await);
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
                inertia_page(app, target)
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
        let review = reviewed_deletion(&inertia_page(app, &path).await);
        let (first, second) = tokio::join!(app.delete(&path).json(review.clone()), peer.delete(&path).json(review));
        let (winner, loser) = if first.header("location").is_some() {
            (first, second)
        } else {
            (second, first)
        };
        winner.assert_redirect_to("/");
        loser.assert_not_found();
        inertia_page(app, &path).await.assert_not_found();
        inertia_page(app, &other)
            .await
            .assert_inertia()
            .equals("models.0.hasEvidence", true)
            .equals("status", "Archived");
    })
    .await;
}

#[laravel::test]
async fn evidence_refresh_sees_archives_committed_after_control_binding() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Gate").await;
        app.post(format!("{path}/models"))
            .json(json!({"name":"Dusk"}))
            .await
            .assert_redirect();
        let detail = inertia_page(peer, &path).await;
        let page = detail.assert_inertia();
        let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
        let control = id("control.id");
        let model = id("models.0.id");
        let condition = id("conditions.0.id");
        let variant = id("variants.0.id");
        laravel::db::query!(
            "INSERT INTO combination_totals (control_id, model_id, condition_id, variant_id, to_unacceptable)
             VALUES ({control}, {model}, {condition}, {variant}, 1)"
        )
        .statement()
        .await
        .unwrap();

        let bound = std::sync::Arc::new(tokio::sync::Notify::new());
        let locked = tokio::sync::Notify::new();
        let archive = laravel::db::transaction(async |_| {
            let signal = bound.clone();
            laravel::db::listen(move |query| {
                if query.sql.to_lowercase().starts_with("select") && query.sql.contains("controls") {
                    signal.notify_one();
                }
            });
            // Hold SQLite's writer lock until binding has read the original control.
            locked.notify_one();
            tokio::time::timeout(std::time::Duration::from_secs(5), bound.notified())
                .await
                .unwrap();
            laravel::db::query!("UPDATE controls SET archived = 1, revision = revision + 1 WHERE id = {control}")
                .statement()
                .await?;
            laravel::db::query!("UPDATE strategy_models SET archived = 1, revision = revision + 1 WHERE id = {model}")
                .statement()
                .await
        });
        let refresh = async {
            locked.notified().await;
            inertia_page(app, &format!("{path}/evidence")).await
        };
        let (commit, response) = tokio::join!(archive, refresh);
        commit.unwrap();
        response
            .assert_inertia()
            .equals("control.archived", true)
            .equals("rows.0.modelArchived", true)
            .equals("models.0.archived", true);
    })
    .await;
}

#[laravel::test]
async fn only_one_review_can_clear_evidence_even_when_identical_totals_return() {
    with_clients(async |app, peer| {
        let path = create_control(app, "Gate").await;
        let other = create_control(app, "Porch").await;
        app.post(format!("{path}/models"))
            .json(json!({"name":"Timer"}))
            .await
            .assert_redirect();
        let detail = inertia_page(app, &path).await;
        let page = detail.assert_inertia();
        let id = |key: &str| page.prop(key).unwrap().as_str().unwrap();
        let control = id("control.id");
        let model = id("models.0.id");
        let condition = id("conditions.0.id");
        let variant = id("variants.0.id");
        let insert = async || {
            laravel::db::query!(
                "INSERT INTO combination_totals (control_id,model_id,condition_id,variant_id,
                acceptable_ms,unacceptable_ms,to_acceptable,to_unacceptable)
                VALUES ({control},{model},{condition},{variant},9223372036854775807,2,3,9007199254740993)"
            )
            .statement()
            .await
            .unwrap();
        };
        insert().await;
        let url = format!("{path}/evidence");
        let review = async |client: &Application| {
            let response = inertia_page(client, &url).await;
            let mut data = response.assert_inertia().prop("rows.0").unwrap().clone();
            data["confirmed"] = json!(true);
            data
        };
        let original = review(app).await;
        for field in [
            "confirmed",
            "acceptableMs",
            "unacceptableMs",
            "toAcceptable",
            "toUnacceptable",
            "modelId",
            "conditionId",
            "variantId",
        ] {
            let mut wrong = original.clone();
            wrong[field] = if field == "confirmed" { json!(false) } else { json!("1") };
            app.delete(&url).json(wrong).await.assert_unprocessable();
        }
        app.delete(format!("{other}/evidence"))
            .json(original.clone())
            .await
            .assert_unprocessable();
        assert_eq!(review(peer).await, original);
        laravel::db::query!("UPDATE combination_totals SET to_acceptable = 4 WHERE control_id = {control}")
            .statement()
            .await
            .unwrap();
        laravel::db::query!("UPDATE combination_totals SET to_acceptable = 3 WHERE control_id = {control}")
            .statement()
            .await
            .unwrap();
        app.delete(&url)
            .json(original)
            .await
            .assert_unprocessable()
            .assert_invalid(&["confirmed"]);
        let first = review(app).await;
        let second = review(peer).await;
        let (a, b) = tokio::join!(async { app.delete(&url).json(first.clone()).await }, async {
            peer.delete(&url).json(second).await
        });
        if a.status().is_redirection() {
            b.assert_unprocessable().assert_invalid(&["confirmed"]);
        } else {
            a.assert_unprocessable().assert_invalid(&["confirmed"]);
            b.assert_redirect();
        }
        inertia_page(app, &url).await.assert_inertia().equals("rows", json!([]));
        insert().await;
        app.delete(&url)
            .json(first)
            .await
            .assert_unprocessable()
            .assert_invalid(&["confirmed"]);
        inertia_page(peer, &url)
            .await
            .assert_inertia()
            .equals("rows.0.acceptableMs", "9223372036854775807");
    })
    .await;
}
