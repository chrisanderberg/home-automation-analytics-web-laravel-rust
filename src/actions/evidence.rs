use laravel::{db, str::Uuid};

#[laravel::input]
#[validate(anyone)]
#[serde(deny_unknown_fields)]
pub struct Contribution {
    control_id: Uuid,
    model_id: Uuid,
    condition_id: Uuid,
    variant_id: Uuid,
    #[validate(min_value(0))]
    acceptable_ms: i64,
    #[validate(min_value(0))]
    unacceptable_ms: i64,
    #[validate(min_value(0))]
    to_acceptable: i64,
    #[validate(min_value(0))]
    to_unacceptable: i64,
}

pub async fn is_accepted(key: Uuid) -> laravel::Result<bool> {
    db::table("accepted_contributions")
        .filter(db::col("id").eq(key))
        .exists()
        .await
}

pub enum Acceptance {
    Accepted,
    Duplicate,
    Overflow,
    InvalidPayload,
    InvalidCombination,
    InactiveCombination,
}

pub async fn accept(key: Uuid, input: Contribution) -> laravel::Result<Acceptance> {
    db::transaction(async |_| {
        // SQLite reserves the writer before this second check, closing the preflight race.
        if is_accepted(key).await? {
            return Ok(Acceptance::Duplicate);
        }
        add(key, input).await
    })
    .await
}

async fn add(key: Uuid, input: Contribution) -> laravel::Result<Acceptance> {
    let Contribution {
        control_id,
        model_id,
        condition_id,
        variant_id,
        acceptable_ms,
        unacceptable_ms,
        to_acceptable,
        to_unacceptable,
    } = input;
    let increments = [acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable];
    if increments == [0; 4] {
        return Ok(Acceptance::InvalidPayload);
    }
    let archived = db::query!(
        "SELECT c.archived OR m.archived OR d.archived OR v.archived
        FROM controls c
        JOIN strategy_models m ON m.control_id = c.id
        JOIN conditions d ON d.control_id = c.id
        JOIN evaluation_variants v ON v.control_id = c.id
        WHERE c.id = {control_id} AND m.id = {model_id} AND d.id = {condition_id} AND v.id = {variant_id}"
    )
    .scalar::<bool>()
    .await?;
    match archived {
        None => return Ok(Acceptance::InvalidCombination),
        Some(true) => return Ok(Acceptance::InactiveCombination),
        Some(false) => {}
    }
    let changed = db::query!(
        "INSERT INTO combination_totals
        (control_id, model_id, condition_id, variant_id, acceptable_ms, unacceptable_ms, to_acceptable, to_unacceptable)
        VALUES ({control_id}, {model_id}, {condition_id}, {variant_id},
                {acceptable_ms}, {unacceptable_ms}, {to_acceptable}, {to_unacceptable})
        ON CONFLICT (control_id, model_id, condition_id, variant_id) DO UPDATE SET
            acceptable_ms = acceptable_ms + excluded.acceptable_ms,
            unacceptable_ms = unacceptable_ms + excluded.unacceptable_ms,
            to_acceptable = to_acceptable + excluded.to_acceptable,
            to_unacceptable = to_unacceptable + excluded.to_unacceptable
        WHERE acceptable_ms <= 9223372036854775807 - excluded.acceptable_ms
          AND unacceptable_ms <= 9223372036854775807 - excluded.unacceptable_ms
          AND to_acceptable <= 9223372036854775807 - excluded.to_acceptable
          AND to_unacceptable <= 9223372036854775807 - excluded.to_unacceptable"
    )
    .update()
    .await?;
    if changed == 0 {
        return Ok(Acceptance::Overflow);
    }
    db::query!("INSERT INTO accepted_contributions (id) VALUES ({key})")
        .statement()
        .await?;
    Ok(Acceptance::Accepted)
}
