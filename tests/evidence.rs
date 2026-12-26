mod control_fixtures;

use laravel::testing::prelude::*;
use serde_json::{Value, json};

const EVIDENCE: &str = "/api/v1/evidence";
const KEY: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const OTHER_KEY: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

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
async fn retry_after_a_lost_response_confirms_acceptance_without_adding_again() {
    with_senders(async |app, peer, contribution| {
        drop(submit(app, KEY, &contribution).await);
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
        submit(peer, OTHER_KEY, &contribution).await.assert_no_content();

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
        submit(app, OTHER_KEY, &initial).await.assert_no_content();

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

async fn assert_totals(app: &Application, contribution: &Value, condition: &str, totals: [&str; 4]) {
    let control = contribution["control_id"].as_str().unwrap();
    app.get(format!("/controls/{control}/evidence"))
        .header("X-Inertia", "true")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("rows.0.condition", condition)
        .equals("rows.0.acceptableMs", totals[0])
        .equals("rows.0.unacceptableMs", totals[1])
        .equals("rows.0.toAcceptable", totals[2])
        .equals("rows.0.toUnacceptable", totals[3])
        .missing("rows.1");
}

#[laravel::test]
async fn a_retry_confirms_a_duplicate_only_after_the_first_writer_commits() {
    with_senders(async |_, peer, contribution| {
        let control = contribution["control_id"].as_str().unwrap();
        let model = contribution["model_id"].as_str().unwrap();
        let condition = contribution["condition_id"].as_str().unwrap();
        let variant = contribution["variant_id"].as_str().unwrap();
        laravel::db::transaction(async |tx| {
            laravel::db::query!(
                tx,
                "INSERT INTO combination_totals
                 (control_id, model_id, condition_id, variant_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable)
                 VALUES ({control}, {model}, {condition}, {variant}, 1200, 3400, 5, 7)"
            )
            .statement()
            .await?;
            laravel::db::query!(tx, "INSERT INTO accepted_contributions (id) VALUES ({KEY})")
                .statement()
                .await?;

            submit(peer, KEY, &contribution)
                .await
                .assert_status(503)
                .assert_header("retry-after", "5")
                .assert_exact_json(json!({"error":"temporarily_unavailable"}));
            Ok(())
        })
        .await
        .unwrap();

        submit(peer, KEY, &contribution)
            .await
            .assert_status(409)
            .assert_exact_json(json!({"error":"duplicate_contribution"}));
        assert_totals(peer, &contribution, "Weekend", ["1200", "3400", "5", "7"]).await;
    })
    .await;
}

#[laravel::test]
async fn a_busy_writer_leaves_totals_and_the_retry_key_untouched() {
    with_senders(async |app, peer, contribution| {
        submit(app, OTHER_KEY, &contribution).await.assert_no_content();
        let response = laravel::db::transaction(async |_| {
            let start = std::time::Instant::now();
            let response = submit(peer, KEY, &contribution).await;
            assert!(start.elapsed() >= std::time::Duration::from_secs(5));
            Ok(response)
        })
        .await
        .unwrap();
        response
            .assert_status(503)
            .assert_header("retry-after", "5")
            .assert_exact_json(json!({"error":"temporarily_unavailable"}));
        let doc: Value = serde_json::from_str(include_str!("../docs/openapi.json")).unwrap();
        let unavailable = &doc["paths"][EVIDENCE]["post"]["responses"]["503"];
        let delay = response.header("retry-after").unwrap().parse::<u64>().unwrap();
        assert!(jsonschema::is_valid(
            &unavailable["headers"]["Retry-After"]["schema"],
            &json!(delay)
        ));
        assert!(jsonschema::is_valid(
            &unavailable["content"]["application/json"]["schema"],
            &response.json()
        ));
        assert_totals(app, &contribution, "Weekend", ["1200", "3400", "5", "7"]).await;
        submit(peer, KEY, &contribution).await.assert_no_content();
        assert_totals(app, &contribution, "Weekend", ["2400", "6800", "10", "14"]).await;
    })
    .await;
}

#[laravel::test]
async fn a_failed_body_read_returns_a_sanitized_error_and_leaves_the_key_reusable() {
    use http_body_util::{BodyExt, Limited};
    use laravel::axum::{body::Body, http::Request};
    use tower::ServiceExt;

    with_senders(async |app, peer, contribution| {
        let broken = Limited::new(Body::from("x"), 0).map_err(|_| std::io::Error::other("synthetic read failure"));
        let request = Request::post(EVIDENCE)
            .header("authorization", format!("Bearer {}", token()))
            .header("idempotency-key", KEY)
            .header("content-type", "application/json")
            .body(Body::new(broken))
            .unwrap();
        let response = app.clone().into_router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 500);
        assert!(!response.headers().contains_key("retry-after"));
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            json!({"error":"internal_error"})
        );
        submit(peer, KEY, &contribution).await.assert_no_content();
    })
    .await;
}

#[laravel::test]
async fn a_registry_failure_rolls_back_the_addition_without_exposing_the_error() {
    with_senders(async |app, peer, contribution| {
        submit(app, OTHER_KEY, &contribution).await.assert_no_content();
        laravel::db::query!(
            "CREATE TRIGGER reject_registration BEFORE INSERT ON accepted_contributions
             BEGIN SELECT RAISE(ABORT, 'synthetic storage failure'); END"
        )
        .statement()
        .await
        .unwrap();

        submit(peer, KEY, &contribution)
            .await
            .assert_status(500)
            .assert_header_missing("retry-after")
            .assert_exact_json(json!({"error":"internal_error"}));
        assert_totals(app, &contribution, "Weekend", ["1200", "3400", "5", "7"]).await;

        laravel::db::query!("DROP TRIGGER reject_registration")
            .statement()
            .await
            .unwrap();
        submit(peer, KEY, &contribution).await.assert_no_content();
        assert_totals(app, &contribution, "Weekend", ["2400", "6800", "10", "14"]).await;
    })
    .await;
}

#[laravel::test]
async fn concurrent_distinct_keys_accumulate_both_contributions() {
    with_senders(async |app, peer, contribution| {
        let mut other = contribution.clone();
        other["acceptable_ms"] = json!(1);
        other["unacceptable_ms"] = json!(2);
        other["to_acceptable"] = json!(3);
        other["to_unacceptable"] = json!(4);
        let (first, second) = tokio::join!(submit(app, KEY, &contribution), submit(peer, OTHER_KEY, &other));
        first.assert_no_content();
        second.assert_no_content();
        assert_totals(peer, &contribution, "Weekend", ["1201", "3402", "8", "11"]).await;
    })
    .await;
}

#[laravel::test]
async fn concurrent_reuse_across_conditions_only_counts_the_winner() {
    with_senders(async |app, peer, weekend| {
        let lookup = peer
            .post("/api/v1/experiments/lookup")
            .token(token())
            .json(json!({"name":"Gate"}))
            .await;
        lookup.assert_ok();
        let mut all = weekend.clone();
        all["condition_id"] = lookup.json()["conditions"][0]["id"].clone();
        let (first, second) = tokio::join!(submit(app, KEY, &weekend), submit(peer, KEY, &all));
        let (winner, duplicate, condition) = if first.status() == 204 {
            (first, second, "Weekend")
        } else {
            (second, first, "All")
        };
        winner.assert_no_content();
        duplicate
            .assert_status(409)
            .assert_exact_json(json!({"error":"duplicate_contribution"}));
        assert_totals(peer, &weekend, condition, ["1200", "3400", "5", "7"]).await;
    })
    .await;
}

#[path = "evidence/export.rs"]
mod export;
#[path = "evidence/lifecycle.rs"]
mod lifecycle;

#[laravel::test]
async fn rankings_score_accumulated_evidence_and_keep_empty_pairs_visible() {
    with_senders(async |app, peer, mut contribution| {
        contribution["acceptable_ms"] = json!(900);
        contribution["unacceptable_ms"] = json!(100);
        contribution["to_acceptable"] = json!(1);
        contribution["to_unacceptable"] = json!(3);
        submit(app, KEY, &contribution).await.assert_no_content();

        let control = contribution["control_id"].as_str().unwrap();
        peer.get(format!("/controls/{control}/rankings"))
            .header("X-Inertia", "true")
            .await
            .assert_ok()
            .assert_inertia()
            .component("Controls/Rankings")
            .equals("variants.0.name", "Default")
            .equals("variantId", contribution["variant_id"].clone())
            .equals("conditions.0.name", "All")
            .equals("conditions.1.name", "Weekend")
            .equals("rows.0.model.name", "Timer")
            .equals("rows.0.cells.0.status", "No evidence")
            .equals("rows.0.cells.0.rank", Value::Null)
            .equals("rows.0.cells.1.score", "75.00%")
            .equals("rows.0.cells.1.details.acceptableMs", "900")
            .equals("rows.0.cells.1.details.unacceptableMs", "100")
            .equals("rows.0.cells.1.details.toUnacceptable", "3")
            .equals("rows.0.cells.1.details.toAcceptable", "1")
            .equals("rows.0.cells.1.details.failureRate", "3.333333")
            .equals("rows.0.cells.1.details.recoveryRate", "10")
            .equals("rows.0.cells.1.details.observed", "90.00%")
            .equals("rows.0.cells.1.rank", 1);
    })
    .await;
}

async fn ranking_matrix(app: &Application, contribution: &Value, totals: [[i64; 4]; 6]) -> Value {
    let path = format!("/controls/{}", contribution["control_id"].as_str().unwrap());
    for name in ["Fixed", "Sunset"] {
        app.post(format!("{path}/models"))
            .json(json!({"name":name}))
            .await
            .assert_redirect();
    }
    let detail = app.get(&path).header("X-Inertia", "true").await.json();
    let props = &detail["props"];
    for (index, [acceptable, unacceptable, recoveries, failures]) in totals.into_iter().enumerate() {
        if [acceptable, unacceptable, recoveries, failures] == [0; 4] {
            continue;
        }
        let mut body = contribution.clone();
        body["model_id"] = props["models"][index / 2]["id"].clone();
        body["condition_id"] = props["conditions"][index % 2]["id"].clone();
        body["acceptable_ms"] = json!(acceptable);
        body["unacceptable_ms"] = json!(unacceptable);
        body["to_acceptable"] = json!(recoveries);
        body["to_unacceptable"] = json!(failures);
        let key = format!("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa{index}");
        submit(app, &key, &body).await.assert_no_content();
    }
    app.get(format!("{path}/rankings"))
        .header("X-Inertia", "true")
        .await
        .json()["props"]["rows"]
        .clone()
}

#[laravel::test]
async fn rankings_compare_exact_scores_globally_before_rounding() {
    with_senders(async |app, _, contribution| {
        let max = i64::MAX;
        let rows = ranking_matrix(
            app,
            &contribution,
            [
                [900, 100, 1, 3],
                [1, 1, 1, 1],
                [max, max, max, max],
                [max - 1, max, max, max],
                [1, 3, 1, 1],
                [0; 4],
            ],
        )
        .await;
        assert_eq!(rows[0]["cells"][0]["rank"], 1);
        assert_eq!(rows[0]["cells"][1]["rank"], 2);
        assert_eq!(rows[1]["cells"][0]["rank"], 2);
        assert_eq!(rows[1]["cells"][1]["rank"], 4);
        assert_eq!(rows[2]["cells"][0]["rank"], 5);
        assert_eq!(rows[1]["cells"][0]["score"], "50.00%");
        assert_eq!(rows[1]["cells"][1]["score"], "50.00%");
        assert_eq!(rows[1]["cells"][0]["details"]["acceptableMs"], "9223372036854775807");
        assert_eq!(rows[1]["cells"][0]["details"]["observed"], "50.00%");
        assert_eq!(
            rows[1]["cells"][1]["precise"],
            "50.00000000% (85070591730234615838173535747377725442/170141183460469231685570443531610226691)"
        );
    })
    .await;
}

#[laravel::test]
async fn rankings_explain_incomplete_and_one_direction_evidence() {
    with_senders(async |app, _, contribution| {
        let rows = ranking_matrix(
            app,
            &contribution,
            [
                [0, 0, 1, 0],
                [1, 0, 0, 0],
                [1, 1, 0, 0],
                [1, 1, 1, 0],
                [1, 1, 0, 1],
                [0; 4],
            ],
        )
        .await;
        let transitions = &rows[0]["cells"][0]["details"];
        assert_eq!(transitions["toAcceptable"], "1");
        assert!(transitions["observed"].is_null());
        assert!(transitions["failureRate"].is_null());
        assert!(transitions["recoveryRate"].is_null());
        let partial = &rows[0]["cells"][1]["details"];
        assert_eq!(partial["observed"], "100.00%");
        assert_eq!(partial["failureRate"], "0");
        assert!(partial["recoveryRate"].is_null());
        assert_eq!(rows[1]["cells"][0]["details"]["observed"], "50.00%");
        assert_eq!(rows[1]["cells"][1]["details"]["failureRate"], "0");
        assert_eq!(rows[2]["cells"][0]["details"]["recoveryRate"], "0");
        for (row, column) in [(0, 0), (0, 1), (1, 0)] {
            let cell = &rows[row]["cells"][column];
            assert_eq!(cell["status"], "Insufficient evidence");
            assert!(cell["rank"].is_null());
            assert!(cell["score"].is_null());
        }
        assert_eq!(
            rows[0]["cells"][0]["reasons"],
            json!(["No acceptable time", "No unacceptable time"])
        );
        assert_eq!(
            rows[0]["cells"][1]["reasons"],
            json!(["No unacceptable time", "No transitions"])
        );
        assert_eq!(rows[1]["cells"][0]["reasons"], json!(["No transitions"]));
        for (row, column, rank, score) in [(1, 1, 1, "100.00%"), (2, 0, 2, "0.00%")] {
            let cell = &rows[row]["cells"][column];
            assert_eq!(cell["rank"], rank);
            assert_eq!(cell["score"], score);
            assert_eq!(cell["status"], "One-direction estimate");
        }
    })
    .await;
}

#[laravel::test]
async fn rankings_default_to_first_active_variant_and_switch_by_identifier() {
    with_senders(async |app, _, contribution| {
        submit(app, KEY, &contribution).await.assert_no_content();
        let path = format!("/controls/{}", contribution["control_id"].as_str().unwrap());
        app.post(format!("{path}/variants"))
            .json(json!({"name":"alternate"}))
            .await
            .assert_redirect();
        let report = format!("{path}/rankings");
        let initial = app.get(&report).header("X-Inertia", "true").await;
        initial
            .assert_inertia()
            .equals("variants.0.name", "alternate")
            .equals("rows.0.cells.1.status", "No evidence");
        let default = contribution["variant_id"].as_str().unwrap();
        app.get(format!("{report}?variant={default}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows.0.cells.1.score", "20.13%");
        let alternate = initial.json()["props"]["variants"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned();
        app.put(format!("{path}/variants/{alternate}/archive"))
            .await
            .assert_redirect();
        app.get(format!("{report}?variant={alternate}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("variants.0.archived", true)
            .equals("variantId", &alternate)
            .equals("rows.0.cells.1.status", "No evidence");
        app.get(&report)
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("variantId", default);

        app.put(format!("{path}/variants/{default}/archive"))
            .await
            .assert_redirect();
        app.get(&report)
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("variants.1.archived", true)
            .equals("variantId", Value::Null)
            .equals("rows", json!([]));
    })
    .await;
}

#[laravel::test]
async fn rankings_rerank_only_selected_weekend_pairs() {
    with_senders(async |app, _, contribution| {
        let rows = ranking_matrix(
            app,
            &contribution,
            [[9, 1, 1, 1], [3, 1, 1, 1], [2, 1, 1, 1], [1, 1, 1, 1], [0; 4], [0; 4]],
        )
        .await;
        assert_eq!(rows[0]["cells"][1]["rank"], 2);
        let control = contribution["control_id"].as_str().unwrap();
        let weekend = contribution["condition_id"].as_str().unwrap();
        let report = format!("/controls/{control}/rankings?conditions={weekend}");
        app.get(&report)
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("conditions.0.name", "Weekend")
            .missing("conditions.1")
            .equals("rows.0.cells.0.rank", 1)
            .equals("rows.1.cells.0.rank", 2)
            .equals("rows.2.cells.0.status", "No evidence");
        let model = rows[1]["model"]["id"].as_str().unwrap();
        app.get(format!("{report}&models={model}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows.0.model.id", model)
            .equals("rows.0.cells.0.rank", 1)
            .missing("rows.1");
        app.get(format!("{report}&models=none"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows", json!([]));
    })
    .await;
}

#[laravel::test]
async fn rankings_include_archived_evidence_only_by_explicit_choice() {
    with_senders(async |app, _, contribution| {
        submit(app, KEY, &contribution).await.assert_no_content();
        let path = format!("/controls/{}", contribution["control_id"].as_str().unwrap());
        let model = contribution["model_id"].as_str().unwrap();
        let weekend = contribution["condition_id"].as_str().unwrap();
        let variant = contribution["variant_id"].as_str().unwrap();
        for (group, id) in [("models", model), ("conditions", weekend), ("variants", variant)] {
            app.put(format!("{path}/{group}/{id}/archive")).await.assert_redirect();
        }
        app.get(format!(
            "{path}/rankings?models={model}&conditions={weekend}&variant={variant}"
        ))
        .header("X-Inertia", "true")
        .await
        .assert_inertia()
        .equals("conditions.0.archived", true)
        .equals("rows.0.model.archived", true)
        .equals("rows.0.cells.0.rank", 1);
        app.get(format!("{path}/rankings"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("variantId", Value::Null)
            .missing("conditions.1")
            .equals("rows", json!([]));
    })
    .await;
}

#[laravel::test]
async fn compare_requires_distinct_variants_and_only_defaults_to_active_choices() {
    with_senders(async |app, _, contribution| {
        let path = format!("/controls/{}", contribution["control_id"].as_str().unwrap());
        let default = contribution["variant_id"].as_str().unwrap();
        let report = format!("{path}/compare");
        app.get(&report)
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("baseline", default)
            .equals("alternative", Value::Null);
        app.post(format!("{path}/variants"))
            .json(json!({"name":"alternate"}))
            .await
            .assert_redirect();
        let initial = app.get(&report).header("X-Inertia", "true").await;
        initial
            .assert_inertia()
            .equals("variants.0.name", "alternate")
            .equals("alternative", default)
            .equals("summary", Value::Null)
            .equals("rows", json!([]));
        let alternate = initial.json()["props"]["variants"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned();
        initial.assert_inertia().equals("baseline", alternate.clone());
        app.get(format!("{report}?alternative={alternate}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("baseline", default)
            .equals("alternative", alternate.clone());
        app.get(format!("{report}?baseline={default}&alternative={default}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("alternative", Value::Null)
            .equals("rows", json!([]));
        app.put(format!("{path}/variants/{alternate}/archive"))
            .await
            .assert_redirect();
        app.get(&report)
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("baseline", default)
            .equals("alternative", Value::Null)
            .equals("variants.0.archived", true);
        app.get(format!("{report}?baseline={default}&alternative={alternate}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("alternative", alternate);
    })
    .await;
}

#[laravel::test]
async fn compare_reranks_shared_pairs_and_reverses_unrounded_changes() {
    with_senders(async |app, _, mut body| {
        let path = format!("/controls/{}", body["control_id"].as_str().unwrap());
        for (group, name) in [
            ("models", "Absent"),
            ("models", "Fixed"),
            ("models", "Light"),
            ("models", "Sunset"),
            ("variants", "Strict"),
            ("variants", "Tied"),
            ("variants", "Wide"),
        ] {
            app.post(format!("{path}/{group}"))
                .json(json!({"name":name}))
                .await
                .assert_redirect();
        }
        let detail = app.get(&path).header("X-Inertia", "true").await.json();
        let props = &detail["props"];
        for (i, scores) in [
            [90000, 0, 0, 0],
            [60004, 70006, 80000, 75000],
            [50000, 80000, 80000, 75000],
            [50000, 80000, 70000, 60000],
            [40000, 40000, 40000, 30000],
        ]
        .into_iter()
        .enumerate()
        {
            body["model_id"] = props["models"][i]["id"].clone();
            for (j, score) in scores.into_iter().enumerate() {
                if score == 0 {
                    continue;
                }
                body["variant_id"] = props["variants"][j]["id"].clone();
                body["acceptable_ms"] = json!(score);
                body["unacceptable_ms"] = json!(100000 - score);
                body["to_acceptable"] = json!(1);
                body["to_unacceptable"] = json!(1);
                submit(app, &format!("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaa{i}{j}"), &body)
                    .await
                    .assert_no_content();
            }
        }
        let report = format!("{path}/compare");
        let fixed = props["models"][1]["id"].as_str().unwrap();
        let weekend = body["condition_id"].as_str().unwrap();
        app.get(format!("{report}?models={fixed}&conditions={weekend}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows.0.model.name", "Fixed")
            .equals("rows.0.baseline.rank", 1)
            .equals("rows.0.alternative.rank", 1)
            .equals("summary.unchanged", 1)
            .equals("exclusions", json!([]));
        let other = app.post("/controls").json(json!({"name":"Other"})).await;
        let other = app
            .get(other.header("location").unwrap())
            .header("X-Inertia", "true")
            .await
            .json();
        let foreign = other["props"]["conditions"][0]["id"].as_str().unwrap();
        for filter in [
            "models=none".to_owned(),
            format!("models={weekend}"),
            format!("conditions={fixed}"),
            format!("conditions={foreign}"),
        ] {
            app.get(format!("{report}?{filter}"))
                .header("X-Inertia", "true")
                .await
                .assert_inertia()
                .equals("rows", json!([]))
                .equals("exclusions", json!([]))
                .equals("summary", Value::Null);
        }
        app.get(&report)
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows.0.model.name", "Fixed")
            .equals("rows.0.condition.name", "Weekend")
            .equals("rows.0.baseline.score", "60.00%")
            .equals("rows.0.baseline.rank", 1)
            .equals("rows.0.alternative.score", "70.01%")
            .equals("rows.0.alternative.rank", 3)
            .equals("exclusions.1.model.name", "Absent")
            .equals("exclusions.1.condition.name", "Weekend")
            .equals("exclusions.1.baseline.score", "90.00%")
            .equals("exclusions.1.baseline.details.acceptableMs", "90000")
            .equals("exclusions.1.baseline.rank", Value::Null)
            .equals("exclusions.1.alternative.rank", Value::Null)
            .equals("exclusions.1.alternative.status", "No evidence")
            .missing("exclusions.1.movement")
            .missing("exclusions.1.change")
            .equals("exclusions.0.baseline.status", "No evidence")
            .equals("exclusions.0.alternative.status", "No evidence")
            .equals("exclusions.5.model.name", "Timer")
            .missing("exclusions.6")
            .equals("rows.0.change", "+10.00")
            .equals(
                "summary",
                json!({
                    "climbs":2, "falls":1, "unchanged":1,
                    "largestClimb":1, "largestFall":-2, "leadersChanged":true
                }),
            )
            .equals("rows.0.movement", -2)
            .equals("rows.1.baseline.rank", 2)
            .equals("rows.2.baseline.rank", 2)
            .equals("rows.1.alternative.rank", 1)
            .equals("rows.2.alternative.rank", 1)
            .equals("rows.3.baseline.rank", 4)
            .equals("rows.3.movement", 0)
            .missing("rows.4");
        let default = props["variants"][0]["id"].as_str().unwrap();
        let strict = props["variants"][1]["id"].as_str().unwrap();
        app.get(format!("{report}?baseline={strict}&alternative={default}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows.0.model.name", "Fixed")
            .equals("summary.climbs", 1)
            .equals("summary.falls", 2)
            .equals("summary.largestClimb", 2)
            .equals("summary.largestFall", -1)
            .equals("exclusions.1.baseline.status", "No evidence")
            .equals("exclusions.1.alternative.score", "90.00%")
            .equals("exclusions.1.alternative.rank", Value::Null)
            .equals("rows.0.change", "-10.00")
            .equals("rows.0.movement", 2)
            .equals("rows.1.movement", -1)
            .equals("rows.2.movement", -1)
            .equals("rows.3.movement", 0)
            .missing("rows.4");
        let tied = props["variants"][2]["id"].as_str().unwrap();
        let wide = props["variants"][3]["id"].as_str().unwrap();
        app.get(format!("{report}?baseline={strict}&alternative={tied}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("summary.leadersChanged", true)
            .equals("summary.unchanged", 2);
        app.get(format!("{report}?baseline={tied}&alternative={wide}"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("summary.leadersChanged", false)
            .equals("summary.unchanged", 4)
            .equals("summary.largestClimb", Value::Null)
            .equals("summary.largestFall", Value::Null);
    })
    .await;
}

#[laravel::test]
async fn compare_explains_both_sides_when_no_pair_qualifies() {
    with_senders(async |app, _, mut body| {
        let path = format!("/controls/{}", body["control_id"].as_str().unwrap());
        app.post(format!("{path}/variants"))
            .json(json!({"name":"Strict"}))
            .await
            .assert_redirect();
        body["unacceptable_ms"] = json!(0);
        body["to_acceptable"] = json!(0);
        body["to_unacceptable"] = json!(0);
        submit(app, KEY, &body).await.assert_no_content();
        app.get(format!("{path}/compare"))
            .header("X-Inertia", "true")
            .await
            .assert_inertia()
            .equals("rows", json!([]))
            .equals("summary", Value::Null)
            .equals("exclusions.0.condition.name", "All")
            .equals("exclusions.1.condition.name", "Weekend")
            .equals("exclusions.1.baseline.status", "Insufficient evidence")
            .equals(
                "exclusions.1.baseline.reasons",
                json!(["No unacceptable time", "No transitions"]),
            )
            .equals("exclusions.1.alternative.status", "No evidence")
            .missing("exclusions.2");
    })
    .await;
}
