mod control_fixtures;

use laravel::testing::prelude::*;
use serde_json::{Value, json};

const EVIDENCE: &str = "/api/v1/evidence";
const KEY: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";

fn token() -> String {
    "x".repeat(32)
}

async fn with_senders(test: impl AsyncFnOnce(&Application, &Application, Value)) {
    let directory = tempfile::tempdir().unwrap();
    let client = || {
        app::configure()
            .for_testing(directory.path())
            .with_envs([
                ("DB_CONNECTION", "sqlite"),
                ("DATABASE_URL", "sqlite://evidence.sqlite?mode=rwc"),
                ("SESSION_DRIVER", "memory"),
                ("APP_DEBUG", "false"),
            ])
            .with_env("ANALYTICS_API_TOKEN", token())
            .create()
    };
    let app = client();
    let peer = client();
    app.scope(async || {
        app.command("migrate --force").await.assert_successful();
        let response = app.post("/controls").json(json!({"name":"Gate"})).await;
        let path = response.header("location").unwrap();
        for (group, name) in [("models", "Timer"), ("conditions", "Weekend")] {
            app.post(format!("{path}/{group}"))
                .json(json!({"name":name}))
                .await
                .assert_redirect();
        }
        let lookup = app
            .post("/api/v1/experiments/lookup")
            .token(token())
            .json(json!({"name":"Gate"}))
            .await;
        lookup.assert_ok();
        let experiment = lookup.json();
        let contribution = json!({
            "control_id":experiment["control"]["id"],
            "model_id":experiment["models"][0]["id"],
            "condition_id":experiment["conditions"][1]["id"],
            "variant_id":experiment["variants"][0]["id"],
            "acceptable_ms":1200, "unacceptable_ms":3400,"to_acceptable":5,"to_unacceptable":7
        });
        test(&app, &peer, contribution).await;
    })
    .await;
}

async fn submit(app: &Application, key: &str, body: &Value) -> laravel::testing::TestResponse {
    app.post(EVIDENCE)
        .token(token())
        .header("idempotency-key", key)
        .json(body)
        .await
}

#[laravel::test]
async fn inspection_counts_an_accepted_contribution_once_after_retry() {
    with_senders(async |app, peer, contribution| {
        submit(app, KEY, &contribution).await.assert_no_content();
        submit(peer, KEY, &contribution)
            .await
            .assert_status(409)
            .assert_exact_json(json!({"error":"duplicate_contribution"}));

        let control = contribution["control_id"].as_str().unwrap();
        peer.get(format!("/controls/{control}/evidence"))
            .header("X-Inertia", "true")
            .await
            .assert_ok()
            .assert_inertia()
            .component("Controls/Evidence")
            .equals("rows.0.model", "Timer")
            .equals("rows.0.condition", "Weekend")
            .equals("rows.0.acceptableMs", "1200")
            .equals("rows.0.unacceptableMs", "3400")
            .equals("rows.0.toAcceptable", "5")
            .equals("rows.0.toUnacceptable", "7")
            .missing("rows.1");
    })
    .await;
}

#[laravel::test]
async fn accepted_evidence_protects_only_the_discovered_combination() {
    with_senders(async |app, peer, contribution| {
        submit(app, KEY, &contribution).await.assert_no_content();
        let path = format!("/controls/{}", contribution["control_id"].as_str().unwrap());
        let detail = peer.get(&path).header("X-Inertia", "true").await;
        detail
            .assert_inertia()
            .equals("control.hasEvidence", true)
            .equals("conditions.0.hasEvidence", false)
            .equals("conditions.1.hasEvidence", true)
            .equals("models.0.hasEvidence", true)
            .equals("variants.0.hasEvidence", true);
        let model = contribution["model_id"].as_str().unwrap();
        peer.delete(format!("{path}/models/{model}"))
            .with_cookies_from(&detail)
            .json(json!({"confirmed":true,"id":model,"revision":1}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["confirmed"]);
    })
    .await;
}

#[laravel::test]
async fn retry_checks_authentication_then_the_key_before_reading_input() {
    with_senders(async |app, peer, contribution| {
        submit(app, KEY, &contribution).await.assert_no_content();
        peer.post(EVIDENCE)
            .token("y".repeat(32))
            .header("idempotency-key", KEY)
            .json(&contribution)
            .await
            .assert_status(401);
        for response in [
            submit(peer, KEY, &contribution).await,
            submit(peer, KEY, &json!({"control_id":"changed"})).await,
            peer.post(EVIDENCE)
                .token(token())
                .header("idempotency-key", KEY.to_uppercase())
                .header("content-type", "application/json")
                .body("{")
                .await,
        ] {
            response
                .assert_status(409)
                .assert_exact_json(json!({"error":"duplicate_contribution"}));
        }
    })
    .await;
}

#[laravel::test]
async fn identical_measurements_with_fresh_keys_add_twice_and_retries_add_nothing() {
    with_senders(async |app, peer, mut contribution| {
        submit(app, KEY, &contribution).await.assert_no_content();
        submit(peer, KEY, &contribution).await.assert_status(409);
        submit(peer, "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", &contribution)
            .await
            .assert_no_content();

        // Fill exactly the remaining capacity. Each additional unit must then overflow.
        let fields = ["acceptable_ms", "unacceptable_ms", "to_acceptable", "to_unacceptable"];
        for (field, total) in fields.into_iter().zip([2400, 6800, 10, 14]) {
            contribution[field] = json!(i64::MAX - total);
        }
        submit(app, "cccccccc-cccc-4ccc-8ccc-cccccccccccc", &contribution)
            .await
            .assert_no_content();
        for field in fields {
            contribution[field] = json!(0);
        }
        for field in fields {
            contribution[field] = json!(1);
            submit(peer, "dddddddd-dddd-4ddd-8ddd-dddddddddddd", &contribution)
                .await
                .assert_status(422)
                .assert_exact_json(json!({"error":"aggregate_overflow"}));
            contribution[field] = json!(0);
        }
    })
    .await;
}

#[laravel::test]
async fn a_failed_first_attempt_leaves_its_key_available() {
    with_senders(async |app, peer, contribution| {
        let mut invalid = contribution.clone();
        invalid["acceptable_ms"] = json!(-1);
        submit(app, KEY, &invalid)
            .await
            .assert_status(422)
            .assert_exact_json(json!({"error":"invalid_payload"}));
        let mut unknown = contribution.clone();
        unknown["model_id"] = json!("aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee");
        submit(peer, KEY, &unknown).await.assert_status(422);
        submit(app, KEY, &contribution).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn contribution_requires_an_object_without_repeated_fields() {
    with_senders(async |app, peer, contribution| {
        let positional = json!([
            contribution["control_id"],
            contribution["model_id"],
            contribution["condition_id"],
            contribution["variant_id"],
            1200,
            3400,
            5,
            7
        ]);
        let repeated = contribution.to_string().replacen('{', r#"{"acceptable_ms":1,"#, 1);
        for body in [repeated, positional.to_string()] {
            app.post(EVIDENCE)
                .token(token())
                .header("idempotency-key", KEY)
                .header("content-type", "application/json")
                .body(body)
                .await
                .assert_status(422)
                .assert_exact_json(json!({"error":"invalid_payload"}));
        }
        submit(peer, KEY, &contribution).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn partial_contributions_require_explicit_zeros() {
    with_senders(async |app, peer, mut contribution| {
        for field in ["acceptable_ms", "unacceptable_ms", "to_acceptable", "to_unacceptable"] {
            let mut incomplete = contribution.clone();
            incomplete.as_object_mut().unwrap().remove(field);
            submit(app, KEY, &incomplete)
                .await
                .assert_status(422)
                .assert_exact_json(json!({"error":"invalid_payload"}));
        }
        contribution["acceptable_ms"] = json!(0);
        contribution["unacceptable_ms"] = json!(0);
        contribution["to_acceptable"] = json!(0);
        submit(peer, KEY, &contribution).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn overflow_in_the_last_increment_preserves_all_totals_and_the_key_can_be_retried() {
    with_senders(async |app, peer, mut contribution| {
        let mut initial = contribution.clone();
        initial["to_unacceptable"] = json!(i64::MAX - 1);
        submit(app, "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", &initial)
            .await
            .assert_no_content();

        submit(peer, KEY, &contribution)
            .await
            .assert_status(422)
            .assert_exact_json(json!({"error":"aggregate_overflow"}));

        let control = contribution["control_id"].as_str().unwrap();
        app.get(format!("/controls/{control}/evidence"))
            .header("X-Inertia", "true")
            .await
            .assert_ok()
            .assert_inertia()
            .equals("rows.0.acceptableMs", "1200")
            .equals("rows.0.unacceptableMs", "3400")
            .equals("rows.0.toAcceptable", "5")
            .equals("rows.0.toUnacceptable", "9223372036854775806")
            .missing("rows.1");

        contribution["to_unacceptable"] = json!(1);
        submit(app, KEY, &contribution).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn contribution_size_is_checked_after_the_key_and_before_json_parsing() {
    with_senders(async |app, peer, contribution| {
        let exact = format!("{:<4096}", contribution.to_string());
        assert_eq!(exact.len(), 4096);
        let send = async |body: String| {
            app.post(EVIDENCE)
                .token(token())
                .header("idempotency-key", KEY)
                .header("content-type", "application/json; charset=utf-8")
                .header("content-length", body.len().to_string())
                .body(body)
                .await
        };
        for body in [format!("{exact} "), "{".repeat(4097)] {
            send(body)
                .await
                .assert_status(413)
                .assert_exact_json(json!({"error":"payload_too_large"}));
        }
        send(exact).await.assert_no_content();
        for size in [4097, 2_100_000] {
            send("{".repeat(size))
                .await
                .assert_status(409)
                .assert_exact_json(json!({"error":"duplicate_contribution"}));
        }
        submit(peer, KEY, &contribution).await.assert_status(409);
    })
    .await;
}

#[laravel::test]
async fn contribution_errors_distinguish_json_syntax_from_media_type() {
    with_senders(async |app, peer, contribution| {
        let send = async |media: &str, body: &str| {
            app.post(EVIDENCE)
                .token(token())
                .header("idempotency-key", KEY)
                .header("content-type", media)
                .body(body.to_owned())
                .await
        };
        let nested = format!("{}{}", "[".repeat(129), "]".repeat(129));
        for body in ["{", "", "{}{}", "  ", &nested[..nested.len() - 1]] {
            send("application/json", body)
                .await
                .assert_status(400)
                .assert_exact_json(json!({"error":"malformed_json"}));
        }
        send("application/json", &nested)
            .await
            .assert_status(422)
            .assert_exact_json(json!({"error":"invalid_payload"}));
        for media in [
            "text/plain",
            "application/problem+json",
            "application/x-www-form-urlencoded",
        ] {
            send(media, &contribution.to_string())
                .await
                .assert_status(415)
                .assert_exact_json(json!({"error":"unsupported_media_type"}));
        }
        submit(peer, KEY, &contribution).await.assert_no_content();
        send("text/plain", "{")
            .await
            .assert_status(409)
            .assert_exact_json(json!({"error":"duplicate_contribution"}));
    })
    .await;
}

#[laravel::test]
async fn contributions_require_discovery_uuid_strings_and_integer_literals() {
    with_senders(async |app, peer, contribution| {
        for field in ["control_id", "model_id", "condition_id", "variant_id"] {
            let mut invalid = contribution.clone();
            for value in [
                Value::Null,
                json!(1),
                json!(contribution[field].as_str().unwrap().replace('-', "")),
            ] {
                invalid[field] = value;
                submit(app, KEY, &invalid)
                    .await
                    .assert_status(422)
                    .assert_exact_json(json!({"error":"invalid_payload"}));
            }
        }
        for literal in ["1.0", "1e0", "9223372036854775808", "true", "null", r#""1""#] {
            let body = contribution
                .to_string()
                .replace(r#""acceptable_ms":1200"#, &format!(r#""acceptable_ms":{literal}"#));
            app.post(EVIDENCE)
                .token(token())
                .header("idempotency-key", KEY)
                .header("content-type", "application/json")
                .body(body)
                .await
                .assert_status(422)
                .assert_exact_json(json!({"error":"invalid_payload"}));
        }
        submit(peer, KEY, &contribution).await.assert_no_content();
    })
    .await;
}

#[path = "evidence/lifecycle.rs"]
mod lifecycle;
