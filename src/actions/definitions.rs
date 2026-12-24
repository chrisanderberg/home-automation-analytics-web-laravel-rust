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
