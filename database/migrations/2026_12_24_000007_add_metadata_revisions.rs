use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for group in ["controls", "strategy_models", "conditions", "evaluation_variants"] {
        tx.schema().alter(group, |table| {
            table.big_integer("revision").default(1);
        }).await?;
    }
    Ok(())
}
