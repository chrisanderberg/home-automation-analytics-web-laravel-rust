use laravel::{db, validation::invalid};
use std::future::IntoFuture;

pub async fn create<T>(
    name_taken: impl IntoFuture<Output = laravel::Result<bool>>,
    conflict: &'static str,
    insert: impl IntoFuture<Output = laravel::Result<T>>,
) -> laravel::Result<()> {
    // Await both queries under the SQLite write lock so concurrent creates see the winner.
    db::transaction(async |_| {
        if name_taken.await? {
            invalid!(name => conflict);
        }
        insert.await?;
        Ok(())
    })
    .await
}

pub async fn edit(
    name_taken: impl IntoFuture<Output = laravel::Result<bool>>,
    update: impl IntoFuture<Output = laravel::Result<u64>>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        if name_taken.await? {
            invalid!(name => "This name already exists. Choose another name.");
        }
        if update.await? == 0 {
            invalid!(revision => "Another operator saved changes. Review the latest values before saving again.");
        }
        Ok(())
    })
    .await
}
