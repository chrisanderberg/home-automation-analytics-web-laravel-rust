use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Only All and Default existed before operators could add definitions.
    for (group, initial_key) in [("conditions", "all"), ("evaluation_variants", "default")] {
        tx.schema().alter(group, |table| {
            table.text("name_key").default(initial_key);
            table.unique(["control_id", "name_key"]);
            table.text("description").nullable();
        }).await?;
        tx.schema().alter(group, |table| {
            table.text("name_key").change();
        }).await?;
    }

    tx.schema().create("strategy_models", |table| {
        table.uuid("id").primary();
        table.foreign_uuid("control_id").constrained();
        table.text("name");
        table.text("name_key");
        table.unique(["control_id", "name_key"]);
        table.text("description").nullable();
    }).await
}
