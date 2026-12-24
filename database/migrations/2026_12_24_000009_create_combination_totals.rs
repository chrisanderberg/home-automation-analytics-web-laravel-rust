use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Composite foreign keys keep all three definitions in the same experiment.
    for index in [
        "CREATE UNIQUE INDEX strategy_models_owner ON strategy_models(control_id, id)",
        "CREATE UNIQUE INDEX conditions_owner ON conditions(control_id, id)",
        "CREATE UNIQUE INDEX evaluation_variants_owner ON evaluation_variants(control_id, id)",
    ] {
        tx.query(index).statement().await?;
    }
    tx.query("CREATE TABLE combination_totals (
        control_id TEXT NOT NULL,
        model_id TEXT NOT NULL,
        condition_id TEXT NOT NULL,
        variant_id TEXT NOT NULL,
        acceptable_ms INTEGER NOT NULL DEFAULT 0 CHECK (acceptable_ms >= 0),
        unacceptable_ms INTEGER NOT NULL DEFAULT 0 CHECK (unacceptable_ms >= 0),
        to_acceptable INTEGER NOT NULL DEFAULT 0 CHECK (to_acceptable >= 0),
        to_unacceptable INTEGER NOT NULL DEFAULT 0 CHECK (to_unacceptable >= 0),
        has_evidence INTEGER GENERATED ALWAYS AS (
            acceptable_ms > 0 OR unacceptable_ms > 0 OR to_acceptable > 0 OR to_unacceptable > 0
        ) VIRTUAL,
        PRIMARY KEY (control_id, model_id, condition_id, variant_id),
        FOREIGN KEY (control_id, model_id) REFERENCES strategy_models(control_id, id),
        FOREIGN KEY (control_id, condition_id) REFERENCES conditions(control_id, id),
        FOREIGN KEY (control_id, variant_id) REFERENCES evaluation_variants(control_id, id)
    ) STRICT, WITHOUT ROWID").statement().await?;
    Ok(())
}
