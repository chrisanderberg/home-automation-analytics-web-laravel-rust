use super::{control_fixtures::create_control, with_senders};
use laravel::prelude::Dates;
use laravel::testing::prelude::*;

const HEADER: &str = "control_id,control_name,control_archived,model_id,model_name,model_archived,condition_id,condition_name,condition_archived,variant_id,variant_name,variant_archived,acceptable_ms,unacceptable_ms,to_acceptable,to_unacceptable\r\n";

#[laravel::test]
async fn empty_control_downloads_only_the_csv_header() {
    with_senders(async |sender, operator, _| {
        let path = create_control(operator, "Empty").await;
        let id = path.rsplit('/').next().unwrap();
        operator.freeze_time();
        let stamp = laravel::now().format("%Y%m%dT%H%M%SZ");
        let file = operator.get(format!("{path}/evidence.csv")).await;
        file.assert_ok()
            .assert_header("content-type", "text/csv; charset=utf-8")
            .assert_header("cache-control", "no-store")
            .assert_header(
                "content-disposition",
                &format!("attachment; filename=\"evidence-{id}-{stamp}.csv\""),
            );
        assert_eq!(file.bytes(), HEADER.as_bytes());
        let api = sender
            .get(format!("/api/v1/controls/{id}/evidence.csv"))
            .token(super::token())
            .await;
        api.assert_ok();
        assert_eq!(api.bytes(), file.bytes());
    })
    .await;
}

#[laravel::test]
async fn archived_export_includes_every_combination_with_exact_names_flags_and_totals() {
    with_senders(async |sender, operator, mut body| {
        let control = body["control_id"].as_str().unwrap().to_owned();
        let path = format!("/controls/{control}");
        let other = create_control(operator, "Other").await;
        let special = "=Été, \"A\"";
        for (target, name) in [
            (format!("{other}/models"), "Other"),
            (format!("{path}/models"), special),
            (format!("{path}/variants"), "@Fast"),
        ] {
            operator
                .post(target)
                .json(serde_json::json!({"name":name,"description":"Excluded"}))
                .await
                .assert_redirect();
        }
        body["acceptable_ms"] = i64::MAX.into();
        super::submit(sender, super::KEY, &body).await.assert_no_content();
        let detail = operator.get(&path).header("X-Inertia", "true").await;
        let page = detail.assert_inertia();
        let id = |field: &str| page.prop(field).unwrap().as_str().unwrap().to_owned();
        let first = id("models.0.id");
        let all = id("conditions.0.id");
        let fast = id("variants.0.id");
        let timer = body["model_id"].as_str().unwrap();
        let weekend = body["condition_id"].as_str().unwrap();
        let default = body["variant_id"].as_str().unwrap();
        for suffix in [
            format!("/models/{timer}"),
            format!("/conditions/{all}"),
            format!("/variants/{fast}"),
            String::new(),
        ] {
            operator.put(format!("{path}{suffix}/archive")).await.assert_redirect();
        }
        let file = operator.get(format!("{path}/evidence.csv?model={timer}")).await;
        file.assert_ok();
        let api = sender
            .get(format!("/api/v1{path}/evidence.csv"))
            .token(super::token())
            .await;
        api.assert_ok();
        assert_eq!(api.bytes(), file.bytes());
        assert!(file.bytes().starts_with(HEADER.as_bytes()));
        let mut reader = csv::Reader::from_reader(file.bytes().as_ref());
        let mut rows = reader.records();
        for model in [[first.as_str(), special, "false"], [timer, "Timer", "true"]] {
            for condition in [[all.as_str(), "All", "true"], [weekend, "Weekend", "false"]] {
                for variant in [[fast.as_str(), "@Fast", "true"], [default, "Default", "false"]] {
                    let totals = if (model[0], condition[0], variant[0]) == (timer, weekend, default) {
                        ["9223372036854775807", "3400", "5", "7"]
                    } else {
                        ["0"; 4]
                    };
                    let mut expected = vec![control.as_str(), "Gate", "true"];
                    expected.extend(model);
                    expected.extend(condition);
                    expected.extend(variant);
                    expected.extend(totals);
                    assert_eq!(rows.next().unwrap().unwrap(), expected);
                }
            }
        }
        assert!(rows.next().is_none());
    })
    .await;
}

#[laravel::test]
async fn concurrent_export_matches_one_committed_state_across_both_conditions() {
    with_senders(async |sender, operator, weekend| {
        let path = format!("/controls/{}", weekend["control_id"].as_str().unwrap());
        let detail = operator.get(&path).header("X-Inertia", "true").await;
        let mut all = weekend.clone();
        all["condition_id"] = detail.assert_inertia().prop("conditions.0.id").unwrap().clone();
        let download = async |app: &Application| {
            let file = app.get(format!("{path}/evidence.csv")).await;
            file.assert_ok();
            file.bytes().clone()
        };
        let before = download(operator).await;
        let write = async {
            super::submit(sender, super::KEY, &all).await.assert_no_content();
            let middle = download(sender).await;
            super::submit(sender, super::OTHER_KEY, &weekend)
                .await
                .assert_no_content();
            middle
        };
        let (middle, during) = tokio::join!(write, download(operator));
        let after = download(operator).await;
        assert_ne!(before, middle);
        assert_ne!(middle, after);
        assert!([before, middle, after].contains(&during));
    })
    .await;
}
