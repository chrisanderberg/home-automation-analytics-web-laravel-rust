use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in ["strategy_models", "conditions", "evaluation_variants"] {
        tx.schema().alter(table, |table| {
            table.boolean("archived").default(false);
        }).await?;
    }
    Ok(())
}
