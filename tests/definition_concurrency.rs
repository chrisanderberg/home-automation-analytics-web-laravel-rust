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
    let directory = tempfile::tempdir().unwrap();
    let app = app::configure()
        .for_testing(directory.path())
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite://controls.sqlite?mode=rwc"),
            ("APP_DEBUG", "false"),
        ])
        .create();
    app.scope(async || exercise_deletion(&app, group).await).await;
}

async fn exercise_deletion(app: &Application, group: &str) {
    use app::models::Control;
    use laravel::db;
    use laravel::model::create;
    use tokio::sync::Notify;

    app.command("migrate --force").await.assert_successful();
    let created = app.post("/controls").json(json!({"name":group})).await;
    created.assert_redirect_contains("/controls/");
    let path = created.header("location").unwrap();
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
        .header("X-Inertia", "true")
        .await
        .assert_inertia()
        .equals("models", json!([]))
        .equals("conditions", json!([]))
        .equals("variants", json!([]));
}
