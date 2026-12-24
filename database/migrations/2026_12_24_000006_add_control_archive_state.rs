use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("controls", |table| {
        table.boolean("archived").default(false);
    }).await?;
    Ok(())
}
