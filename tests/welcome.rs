use laravel::testing::prelude::*;

#[laravel::test]
async fn welcome_compares_synthetic_lighting_models(app: Application) {
    app.get("/comparison")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("control", "Evening lighting")
        .equals("sunset.tight", 84)
        .equals("fixed.tight", 62)
        .equals("sunset.wide", 91)
        .equals("fixed.wide", 96);
}
