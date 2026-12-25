use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE accepted_contributions (id TEXT PRIMARY KEY) STRICT, WITHOUT ROWID")
        .statement().await?;
    Ok(())
}
