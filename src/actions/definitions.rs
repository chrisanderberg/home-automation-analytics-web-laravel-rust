use crate::models::Control;
use laravel::db::{self, col};
use laravel::{str::Uuid, validation::invalid};
use std::future::IntoFuture;

pub async fn create<T>(
    control_id: Uuid,
    name_taken: impl IntoFuture<Output = laravel::Result<bool>>,
    conflict: &'static str,
    insert: impl IntoFuture<Output = laravel::Result<T>>,
) -> laravel::Result<()> {
    // laravel-rust-database 0.4.0 (src/db/transaction.rs) runs BEGIN IMMEDIATE on writable
    // SQLite before the callback, so competing creates serialize before the name check.
    db::transaction(async |_| {
        Control::find_or_fail(control_id).await?;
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

pub async fn delete(
    control_id: Uuid,
    member_column: &'static str,
    id: Uuid,
    confirmed: bool,
    delete_entry: impl IntoFuture<Output = laravel::Result<u64>>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        if !confirmed {
            invalid!(confirmed => "Confirm deletion for this definition.");
        }
        let affected =
            || db::table("combination_totals").filter(col("control_id").eq(control_id) & col(member_column).eq(id));
        if affected().filter(col("has_evidence").eq(true)).exists().await? {
            invalid!(confirmed => "Evidence prevents deletion. Archive this definition to preserve its evidence.");
        }
        affected().filter(col("has_evidence").eq(false)).delete().await?;
        if delete_entry.await? == 0 {
            invalid!(revision => "This definition changed. Review it and confirm deletion again.");
        }
        Ok(())
    })
    .await
}
