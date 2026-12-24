use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("controls", |table| {
        table.uuid("id").primary();
        table.text("name");
        table.text("description").nullable();
        table.text("name_key").unique();
    }).await?;

    for group in ["conditions", "evaluation_variants"] {
        tx.schema().create(group, |table| {
            table.uuid("id").primary();
            table.foreign_uuid("control_id").constrained();
            table.text("name");
            table.index(["control_id"]);
        }).await?;
    }
    Ok(())
}
