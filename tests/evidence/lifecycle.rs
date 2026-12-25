use super::{KEY, submit, with_senders};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const NEXT: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

fn control_path(body: &Value) -> String {
    format!("/controls/{}", body["control_id"].as_str().unwrap())
}

fn definitions(body: &Value) -> [(&str, &str); 3] {
    [
        ("models", body["model_id"].as_str().unwrap()),
        ("conditions", body["condition_id"].as_str().unwrap()),
        ("variants", body["variant_id"].as_str().unwrap()),
    ]
}

async fn inspect(app: &Application, path: &str) -> laravel::testing::TestResponse {
    app.get(format!("{path}/evidence")).header("X-Inertia", "true").await
}

#[laravel::test]
async fn archiving_any_member_suspends_only_fresh_contributions_until_reactivation() {
    with_senders(async |sender, operator, body| {
        submit(sender, KEY, &body).await.assert_no_content();
        let path = control_path(&body);
        let members = definitions(&body).map(|(group, id)| format!("{path}/{group}/{id}"));
        for target in members.iter().chain([&path]) {
            let archive = format!("{target}/archive");
            operator.put(&archive).await.assert_redirect();
            submit(sender, KEY, &body)
                .await
                .assert_status(409)
                .assert_exact_json(json!({"error":"duplicate_contribution"}));
            submit(sender, NEXT, &body)
                .await
                .assert_status(422)
                .assert_exact_json(json!({"error":"inactive_combination"}));
            operator.delete(&archive).await.assert_redirect();
        }
        submit(sender, NEXT, &body).await.assert_no_content();
        inspect(operator, &path)
            .await
            .assert_inertia()
            .equals("rows.0.acceptableMs", "2400")
            .equals("rows.0.unacceptableMs", "6800")
            .equals("rows.0.toAcceptable", "10")
            .equals("rows.0.toUnacceptable", "14")
            .missing("rows.1");
    })
    .await;
}

#[laravel::test]
async fn invalid_references_take_precedence_over_archival_and_leave_the_key_unused() {
    with_senders(async |sender, operator, body| {
        let path = control_path(&body);
        let other = super::control_fixtures::create_control(operator, "Other").await;
        operator
            .post(format!("{other}/models"))
            .json(json!({"name":"Timer"}))
            .await
            .assert_redirect();
        let detail = operator.get(&other).header("X-Inertia", "true").await;
        let page = detail.assert_inertia();
        for archived in [false, true] {
            if archived {
                operator.put(format!("{path}/archive")).await.assert_redirect();
            }
            for (field, id) in [
                ("model_id", json!("aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee")),
                ("model_id", body["condition_id"].clone()),
                ("model_id", page.prop("models.0.id").unwrap().clone()),
                ("condition_id", page.prop("conditions.0.id").unwrap().clone()),
                ("variant_id", page.prop("variants.0.id").unwrap().clone()),
                ("control_id", page.prop("control.id").unwrap().clone()),
            ] {
                let mut invalid = body.clone();
                invalid[field] = id;
                submit(sender, KEY, &invalid)
                    .await
                    .assert_status(422)
                    .assert_exact_json(json!({"error":"invalid_combination"}));
            }
        }
        for control in [&path, &other] {
            inspect(operator, control)
                .await
                .assert_inertia()
                .equals("rows", json!([]));
        }
        operator.delete(format!("{path}/archive")).await.assert_redirect();
        submit(sender, KEY, &body).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn archived_evidence_protects_the_control_and_only_participating_definitions() {
    with_senders(async |sender, operator, body| {
        let path = control_path(&body);
        submit(sender, KEY, &body).await.assert_no_content();
        operator.put(format!("{path}/archive")).await.assert_redirect();
        for (group, id) in definitions(&body) {
            let target = format!("{path}/{group}/{id}");
            operator.put(format!("{target}/archive")).await.assert_redirect();
            operator
                .delete(&target)
                .json(json!({"confirmed":true,"id":id,"revision":2}))
                .await
                .assert_unprocessable()
                .assert_invalid(&["confirmed"]);
        }
        let detail = operator.get(&path).header("X-Inertia", "true").await;
        operator
            .delete(&path)
            .json(super::control_fixtures::reviewed_deletion(&detail))
            .await
            .assert_unprocessable()
            .assert_invalid(&["impact"]);
        let all = detail.assert_inertia().prop("conditions.0.id").unwrap().clone();
        operator
            .delete(format!("{path}/conditions/{}", all.as_str().unwrap()))
            .json(json!({"confirmed":true,"id":all,"revision":1}))
            .await
            .assert_redirect();
        inspect(operator, &path)
            .await
            .assert_inertia()
            .equals("rows.0.condition", "Weekend")
            .equals("rows.0.acceptableMs", "1200");
    })
    .await;
}

#[laravel::test]
async fn pending_identifiers_follow_renames_even_after_name_reuse() {
    with_senders(async |sender, operator, body| {
        let path = control_path(&body);
        let model = body["model_id"].as_str().unwrap();
        operator
            .put(&path)
            .json(json!({"name":"Entrance","revision":1}))
            .await
            .assert_redirect();
        operator
            .put(format!("{path}/models/{model}"))
            .json(json!({"name":"Clock","revision":1}))
            .await
            .assert_redirect();
        let replacement = super::control_fixtures::create_control(operator, "Gate").await;
        operator
            .post(format!("{path}/models"))
            .json(json!({"name":"Timer"}))
            .await
            .assert_redirect();

        submit(sender, KEY, &body).await.assert_no_content();
        inspect(operator, &path)
            .await
            .assert_inertia()
            .equals("control.name", "Entrance")
            .equals("rows.0.model", "Clock")
            .equals("rows.0.modelId", model)
            .equals("rows.0.acceptableMs", "1200")
            .missing("rows.1");
        inspect(operator, &replacement)
            .await
            .assert_inertia()
            .equals("rows", json!([]));
    })
    .await;
}

#[laravel::test]
async fn pending_contributions_to_deleted_models_cannot_reach_replacements() {
    with_senders(async |sender, operator, mut body| {
        let path = control_path(&body);
        let model = body["model_id"].as_str().unwrap();
        operator
            .delete(format!("{path}/models/{model}"))
            .json(json!({"confirmed":true,"id":model,"revision":1}))
            .await
            .assert_redirect();
        operator
            .post(format!("{path}/models"))
            .json(json!({"name":"Timer"}))
            .await
            .assert_redirect();
        submit(sender, KEY, &body)
            .await
            .assert_status(422)
            .assert_exact_json(json!({"error":"invalid_combination"}));
        let evidence = inspect(operator, &path).await;
        let page = evidence.assert_inertia();
        page.equals("rows", json!([]));
        body["model_id"] = page.prop("models.0.id").unwrap().clone();
        submit(sender, KEY, &body).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn overlapping_conditions_and_all_each_require_an_explicit_contribution() {
    with_senders(async |sender, operator, mut body| {
        let path = control_path(&body);
        operator
            .post(format!("{path}/conditions"))
            .json(json!({"name":"Sunday"}))
            .await
            .assert_redirect();
        submit(sender, KEY, &body).await.assert_no_content();
        let evidence = inspect(operator, &path).await;
        let page = evidence.assert_inertia();
        page.equals("rows.0.condition", "Weekend").missing("rows.1");
        body["condition_id"] = page.prop("conditions.1.id").unwrap().clone();
        submit(sender, NEXT, &body).await.assert_no_content();
        body["condition_id"] = page.prop("conditions.0.id").unwrap().clone();
        body["acceptable_ms"] = json!(900);
        submit(sender, "cccccccc-cccc-4ccc-8ccc-cccccccccccc", &body)
            .await
            .assert_no_content();
        inspect(operator, &path)
            .await
            .assert_inertia()
            .equals("rows.0.condition", "All")
            .equals("rows.0.acceptableMs", "900")
            .equals("rows.1.condition", "Sunday")
            .equals("rows.1.acceptableMs", "1200")
            .equals("rows.2.condition", "Weekend")
            .equals("rows.2.acceptableMs", "1200")
            .missing("rows.3");
    })
    .await;
}

#[laravel::test]
async fn racing_archive_preserves_acceptance_or_rejects_the_unused_key_as_inactive() {
    with_senders(async |sender, operator, body| {
        let path = control_path(&body);
        let (submission, archive) = tokio::join!(submit(sender, KEY, &body), operator.put(format!("{path}/archive")));
        archive.assert_redirect();
        let evidence = inspect(operator, &path).await;
        let page = evidence.assert_inertia();
        page.equals("control.archived", true);
        let retry = submit(sender, KEY, &body).await;
        if submission.status().as_u16() == 204 {
            page.equals("rows.0.acceptableMs", "1200").missing("rows.1");
            retry
                .assert_status(409)
                .assert_exact_json(json!({"error":"duplicate_contribution"}));
        } else {
            page.equals("rows", json!([]));
            for response in [submission, retry] {
                response
                    .assert_status(422)
                    .assert_exact_json(json!({"error":"inactive_combination"}));
            }
        }
    })
    .await;
}

#[laravel::test]
async fn racing_deletion_either_protects_accepted_evidence_or_invalidates_the_combination() {
    with_senders(async |sender, operator, body| {
        let path = control_path(&body);
        let model = body["model_id"].as_str().unwrap();
        let (submission, deletion) = tokio::join!(
            submit(sender, KEY, &body),
            operator
                .delete(format!("{path}/models/{model}"))
                .json(json!({"confirmed":true,"id":model,"revision":1}))
        );
        let evidence = inspect(operator, &path).await;
        let page = evidence.assert_inertia();
        let retry = submit(sender, KEY, &body).await;
        if submission.status().as_u16() == 204 {
            deletion.assert_unprocessable().assert_invalid(&["confirmed"]);
            page.equals("rows.0.modelId", model)
                .equals("rows.0.acceptableMs", "1200")
                .missing("rows.1");
            retry
                .assert_status(409)
                .assert_exact_json(json!({"error":"duplicate_contribution"}));
        } else {
            deletion.assert_redirect();
            page.equals("models", json!([])).equals("rows", json!([]));
            for response in [submission, retry] {
                response
                    .assert_status(422)
                    .assert_exact_json(json!({"error":"invalid_combination"}));
            }
            operator
                .get(&path)
                .header("X-Inertia", "true")
                .await
                .assert_inertia()
                .equals("control.hasEvidence", false);
        }
    })
    .await;
}
