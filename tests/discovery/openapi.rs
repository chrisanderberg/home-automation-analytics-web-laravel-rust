use super::*;
use laravel::testing::TestResponse;
use serde_json::Value;

const CSV: &str = "/api/v1/controls/{control_id}/evidence.csv";
const UNKNOWN: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";

fn contract() -> Value {
    let file = std::fs::read("docs/openapi.json").expect("missing discovery contract");
    let doc: Value = serde_json::from_slice(&file).expect("invalid discovery contract");
    assert_eq!(doc["openapi"], "3.1.0");
    assert_eq!(doc["security"], json!([{"bearerAuth":[]}]));
    let bearer = &doc["components"]["securitySchemes"]["bearerAuth"];
    assert_eq!(bearer["type"], "http");
    assert_eq!(bearer["scheme"], "bearer");
    doc
}

fn is_valid_against_schema(doc: &Value, schema: &Value, value: &Value) -> bool {
    let schema = json!({"components": doc["components"], "allOf": [schema]});
    jsonschema::options()
        .should_validate_formats(true)
        .build(&schema)
        .expect("invalid OpenAPI schema")
        .is_valid(value)
}

fn response_spec<'a>(doc: &'a Value, response: &'a Value) -> &'a Value {
    match response["$ref"].as_str() {
        Some(reference) => doc
            .pointer(reference.strip_prefix('#').unwrap())
            .expect("missing response component"),
        None => response,
    }
}

fn check(doc: &Value, path: &str, status: u16, response: TestResponse) {
    let method = if matches!(path, LIST | CSV) { "get" } else { "post" };
    let operation = &doc["paths"][path][method];
    assert!(operation.get("security").is_none());
    let documented = response_spec(doc, &operation["responses"][status.to_string()]);
    if status == 401 {
        let challenge = &documented["headers"]["WWW-Authenticate"];
        assert_eq!(challenge["required"], true);
        assert_eq!(challenge["schema"]["const"], "Bearer");
        response.assert_header("www-authenticate", "Bearer");
    }
    assert_eq!(response.status().as_u16(), status, "{method} {path}");
    if status == 204 {
        response.assert_no_content();
        assert!(documented.get("description").is_some() && documented.get("content").is_none());
        return;
    }
    assert_eq!(response.header("content-type"), Some("application/json"));
    let schema = &documented["content"]["application/json"]["schema"];
    assert!(
        is_valid_against_schema(doc, schema, &response.json()),
        "{method} {path} {status} response violates OpenAPI"
    );
}

#[laravel::test(app = configured)]
async fn openapi_control_collection(app: Application) {
    let doc = contract();
    assert!(doc["paths"][LIST]["get"].get("requestBody").is_none());
    check(&doc, LIST, 200, app.get(LIST).token(token()).await);
    let id = create_control(&app, "Porch").await;
    app.put(format!("/controls/{id}/archive")).await.assert_redirect();
    check(&doc, LIST, 200, app.get(LIST).token(token()).await);
}

async fn lookup(app: &Application, doc: &Value, path: &str, body: Value, status: u16) -> Value {
    let request = &doc["paths"][path]["post"]["requestBody"];
    assert_eq!(request["required"], true);
    assert_eq!(request["content"].as_object().unwrap().len(), 1);
    let schema = &request["content"]["application/json"]["schema"];
    assert_eq!(
        is_valid_against_schema(doc, schema, &body),
        status != 400,
        "{path} request disagrees with OpenAPI"
    );
    let response = app.post(path).token(token()).json(body).await;
    let result = response.json();
    check(doc, path, status, response);
    result
}

#[laravel::test(app = configured)]
async fn openapi_control_lookup(app: Application) {
    let doc = contract();
    let id = create_control(&app, "Porch").await;
    let entry = lookup(&app, &doc, LOOKUP, json!({"name":" porch "}), 200).await;
    assert_eq!(entry["id"], id);
    lookup(&app, &doc, LOOKUP, json!({"name":"Absent"}), 404).await;
    lookup(&app, &doc, LOOKUP, json!({"name":" "}), 400).await;
}

#[laravel::test(app = configured)]
async fn openapi_definition_lookup(app: Application) {
    let doc = contract();
    let id = create_control(&app, "Porch").await;
    app.post(format!("/controls/{id}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    app.put(format!("/controls/{id}/archive")).await.assert_redirect();
    for (kind, name) in [
        ("model", "Timer"),
        ("condition", "All"),
        ("evaluation_variant", "Default"),
    ] {
        let body = json!({"control_id":id,"kind":kind,"name":name});
        let result = lookup(&app, &doc, DEFINITION, body, 200).await;
        assert_eq!(result["control_archived"], true);
        assert_eq!(result["archived"], false);
    }
    let mismatch = json!({"control_id":id,"kind":"model","name":"All"});
    lookup(&app, &doc, DEFINITION, mismatch, 404).await;
    for body in [
        json!({"control_id":id,"kind":"variant","name":"Default"}),
        json!({"control_id":id.replace('-',""),"kind":"condition","name":"All"}),
        json!({"control_id":id,"name":"All"}),
        json!({"kind":"condition","name":"All"}),
    ] {
        lookup(&app, &doc, DEFINITION, body, 400).await;
    }
}

#[laravel::test(app = configured)]
async fn openapi_experiment_lookup(app: Application) {
    use app::models::Control;
    use laravel::model::create;
    let doc = contract();
    create!(Control {
        name: "Empty",
        name_key: "empty"
    })
    .await
    .unwrap();
    let empty = lookup(&app, &doc, EXPERIMENT, json!({"name":"Empty"}), 200).await;
    for group in ["models", "conditions", "variants"] {
        assert_eq!(empty[group], json!([]));
    }
    let id = create_control(&app, "Porch").await;
    app.post(format!("/controls/{id}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    let body = json!({"name":"Porch"});
    let experiment = lookup(&app, &doc, EXPERIMENT, body.clone(), 200).await;
    let model = experiment["models"][0]["id"].as_str().unwrap();
    app.put(format!("/controls/{id}/models/{model}/archive"))
        .await
        .assert_redirect();
    let result = lookup(&app, &doc, EXPERIMENT, body, 200).await;
    assert_eq!(result["models"][0]["archived"], true);
    assert_eq!(result["control"]["archived"], false);
    lookup(&app, &doc, EXPERIMENT, json!({"name":"Absent"}), 404).await;
}

async fn check_auth(app: &Application, status: u16, credential: Option<String>) {
    let doc = contract();
    for path in [LIST, LOOKUP, DEFINITION, EXPERIMENT, EVIDENCE, CSV] {
        let request = if path == CSV {
            app.get(CSV.replace("{control_id}", UNKNOWN))
        } else if path == LIST {
            app.get(path)
        } else {
            app.post(path).json(json!({}))
        };
        let response = match &credential {
            Some(value) => request.token(value.clone()).await,
            None => request.await,
        };
        check(&doc, path, status, response);
    }
}

#[laravel::test(app = disabled)]
async fn openapi_unavailable(app: Application) {
    check_auth(&app, 503, None).await;
}

#[laravel::test(app = configured)]
async fn openapi_bearer_challenge(app: Application) {
    for credential in [
        None,
        Some("y".repeat(32)),
        Some(format!("{}, Bearer {}", token(), token())),
    ] {
        check_auth(&app, 401, credential).await;
    }
}

#[laravel::test(app = configured)]
async fn openapi_lookup_constraints(app: Application) {
    let doc = contract();
    let id = create_control(&app, "Porch").await;
    for path in [LOOKUP, DEFINITION, EXPERIMENT] {
        let fields = if path == DEFINITION {
            json!({"control_id":id,"kind":"model"})
        } else {
            json!({})
        };
        lookup(&app, &doc, path, fields.clone(), 400).await;
        for name in [
            json!(null),
            json!(42),
            json!("\u{85}"),
            json!("\u{2003} "),
            json!("灯".repeat(101)),
        ] {
            let mut body = fields.clone();
            body["name"] = name;
            lookup(&app, &doc, path, body, 400).await;
        }
        let mut body = fields;
        body["name"] = json!("\u{feff}");
        lookup(&app, &doc, path, body.clone(), 404).await;
        body["name"] = json!(format!("  {}  \u{2003} B ", "灯".repeat(98)));
        lookup(&app, &doc, path, body.clone(), 404).await;
        body["extra"] = json!(true);
        lookup(&app, &doc, path, body, 400).await;
        let duplicates = if path == DEFINITION {
            vec![
                format!(r#"{{"control_id":"{id}","kind":"condition","name":"All","name":"All"}}"#),
                format!(r#"{{"control_id":"{id}","kind":"condition","kind":"condition","name":"All"}}"#),
                format!(r#"{{"control_id":"{id}","control_id":"{id}","kind":"condition","name":"All"}}"#),
            ]
        } else {
            vec![r#"{"name":"Porch","name":"Porch"}"#.to_owned()]
        };
        for duplicate in duplicates {
            let response = app
                .post(path)
                .token(token())
                .header("content-type", "application/json")
                .body(duplicate)
                .await;
            check(&doc, path, 400, response);
        }
        let malformed = app
            .post(path)
            .token(token())
            .header("content-type", "application/json")
            .body("{")
            .await;
        check(&doc, path, 400, malformed);
        let form = app.post(path).token(token()).form([("name", "Porch")]).await;
        check(&doc, path, 400, form);
    }
}

#[test]
fn openapi_examples_and_coverage() {
    let doc = contract();
    for schema in doc["components"]["schemas"].as_object().unwrap().values() {
        if schema["type"] == "object" {
            assert_eq!(schema["additionalProperties"], false);
            let required = schema["required"].as_array().unwrap();
            for field in schema["properties"].as_object().unwrap().keys() {
                assert!(required.contains(&json!(field)), "optional field {field}");
            }
        }
    }
    let paths = doc["paths"].as_object().unwrap();
    assert_eq!(paths.len(), 6);
    for (path, item) in paths {
        let operations = item.as_object().unwrap();
        assert_eq!(operations.len(), 1);
        let operation = &item[if matches!(path.as_str(), LIST | CSV) {
            "get"
        } else {
            "post"
        }];
        let responses = operation["responses"].as_object().unwrap();
        assert_eq!(
            responses.len(),
            match path.as_str() {
                LIST => 3,
                CSV => 4,
                EVIDENCE => 9,
                _ => 5,
            }
        );
        let examples = responses
            .iter()
            .filter(|(status, _)| *status != "204")
            .map(|(_, r)| response_spec(&doc, r))
            .chain(operation.get("requestBody"));
        for message in examples {
            let content = &message["content"];
            let media = content.get("text/csv").unwrap_or(&content["application/json"]);
            assert!(
                is_valid_against_schema(&doc, &media["schema"], &media["example"]),
                "{path} example violates OpenAPI"
            );
        }
    }
}

#[laravel::test(app = configured)]
async fn openapi_evidence_submission(app: Application) {
    let doc = contract();
    let operation = &doc["paths"][EVIDENCE]["post"];
    let header = &operation["parameters"][0];
    assert_eq!(header["name"], "Idempotency-Key");
    assert_eq!(header["in"], "header");
    assert_eq!(header["required"], true);
    let key = header["example"].as_str().unwrap();
    assert!(is_valid_against_schema(&doc, &header["schema"], &json!(key)));
    let request = &operation["requestBody"];
    assert_eq!(request["required"], true);
    let media = &request["content"]["application/json"];
    let schema = &media["schema"];
    let mut body = media["example"].clone();
    let post = || app.post(EVIDENCE).token(token());
    let missing = post().json(&body).await;
    missing.assert_exact_json(json!({"error":"missing_idempotency_key"}));
    check(&doc, EVIDENCE, 400, missing);
    for invalid in [
        key.replace('-', ""),
        format!("{key},{key}"),
        "aaaaaaaa-aaaa-7aaa-8aaa-aaaaaaaaaaaa".into(),
        "aaaaaaaa-aaaa-4aaa-0aaa-aaaaaaaaaaaa".into(),
    ] {
        assert!(!is_valid_against_schema(&doc, &header["schema"], &json!(invalid)));
        let response = post().header("idempotency-key", invalid).json(&body).await;
        response.assert_exact_json(json!({"error":"invalid_idempotency_key"}));
        check(&doc, EVIDENCE, 400, response);
    }
    let send = || post().header("idempotency-key", key);
    check(&doc, EVIDENCE, 415, send().body("{}").await);
    let raw = || send().header("content-type", "application/json");
    check(&doc, EVIDENCE, 400, raw().body("{").await);
    let id = create_control(&app, "Porch").await;
    app.post(format!("/controls/{id}/models"))
        .json(json!({"name":"Timer"}))
        .await
        .assert_redirect();
    let experiment = lookup(&app, &doc, EXPERIMENT, json!({"name":"Porch"}), 200).await;
    body["control_id"] = json!(id);
    body["model_id"] = experiment["models"][0]["id"].clone();
    body["variant_id"] = experiment["variants"][0]["id"].clone();
    body["condition_id"] = experiment["conditions"][0]["id"].clone();
    let increments = ["acceptable_ms", "unacceptable_ms", "to_acceptable", "to_unacceptable"];
    for field in increments {
        body[field] = json!(0);
    }
    let mut extra = body.clone();
    extra["extra"] = json!(1);
    extra["acceptable_ms"] = json!(1);
    let mut excessive = body.clone();
    excessive["acceptable_ms"] = json!(9223372036854775808u64);
    for invalid in [&body, &extra, &excessive] {
        assert!(!is_valid_against_schema(&doc, schema, invalid));
        let response = send().json(invalid).await;
        response.assert_exact_json(json!({"error":"invalid_payload"}));
        check(&doc, EVIDENCE, 422, response);
    }
    for field in increments {
        body[field] = json!(i64::MAX);
    }
    assert!(is_valid_against_schema(&doc, schema, &body));
    let archive = format!("/controls/{id}/archive");
    app.put(&archive).await.assert_redirect();
    let inactive = send().json(&body).await;
    inactive.assert_exact_json(json!({"error":"inactive_combination"}));
    check(&doc, EVIDENCE, 422, inactive);
    app.delete(&archive).await.assert_redirect();
    let exact = format!("{:<4096}", body.to_string());
    check(&doc, EVIDENCE, 413, raw().body(format!("{exact} ")).await);
    check(&doc, EVIDENCE, 204, raw().body(exact).await);
    check(&doc, EVIDENCE, 409, raw().body("{").await);
    let overflow = post()
        .header("idempotency-key", "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa")
        .json(&body)
        .await;
    overflow.assert_exact_json(json!({"error":"aggregate_overflow"}));
    check(&doc, EVIDENCE, 422, overflow);
}

#[laravel::test(app = configured)]
async fn openapi_unknown_csv_control(app: Application) {
    let doc = contract();
    let compact = create_control(&app, "Empty").await.replace('-', "");
    for id in [UNKNOWN, "invalid", &compact] {
        let response = app.get(CSV.replace("{control_id}", id)).token(token()).await;
        check(&doc, CSV, 404, response);
    }
}

#[laravel::test(app = configured)]
async fn openapi_csv_attachment(app: Application) {
    let doc = contract();
    let id = create_control(&app, "Empty").await;
    let operation = &doc["paths"][CSV]["get"];
    let parameter = &operation["parameters"][0];
    assert_eq!(parameter["name"], "control_id");
    assert_eq!(parameter["in"], "path");
    assert_eq!(parameter["required"], true);
    assert!(is_valid_against_schema(&doc, &parameter["schema"], &json!(id)));
    let file = app.get(CSV.replace("{control_id}", &id)).token(token()).await;
    file.assert_ok()
        .assert_header("content-type", "text/csv; charset=utf-8");
    let success = &operation["responses"]["200"];
    for name in ["Content-Disposition", "Cache-Control"] {
        let header = &success["headers"][name];
        assert_eq!(header["required"], true);
        let actual = file.header(name).unwrap();
        assert!(is_valid_against_schema(&doc, &header["schema"], &json!(actual)));
    }
    let media = &success["content"]["text/csv"];
    assert_eq!(media["example"], file.text());
    assert!(is_valid_against_schema(&doc, &media["schema"], &json!(file.text())));
}
