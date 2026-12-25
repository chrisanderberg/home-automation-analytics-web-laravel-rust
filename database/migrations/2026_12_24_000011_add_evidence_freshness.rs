use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE combination_totals ADD COLUMN freshness TEXT NOT NULL DEFAULT ''")
        .statement().await?;
    tx.query("UPDATE combination_totals SET freshness = hex(randomblob(16))").statement().await?;

    // A new row must never start at the revision of a previously cleared combination.
    tx.query("CREATE TRIGGER evidence_freshness_insert
        AFTER INSERT ON combination_totals
        BEGIN
            UPDATE combination_totals SET freshness = hex(randomblob(16))
            WHERE control_id = NEW.control_id AND model_id = NEW.model_id
              AND condition_id = NEW.condition_id AND variant_id = NEW.variant_id;
        END").statement().await?;
    tx.query("CREATE TRIGGER evidence_freshness_update
        AFTER UPDATE OF acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable ON combination_totals
        BEGIN
            UPDATE combination_totals SET freshness = hex(randomblob(16))
            WHERE control_id = NEW.control_id AND model_id = NEW.model_id
              AND condition_id = NEW.condition_id AND variant_id = NEW.variant_id;
        END").statement().await?;
    Ok(())
}
