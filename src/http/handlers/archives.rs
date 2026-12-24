use super::controls;
use crate::models::Control;
use laravel::model::update;
use laravel::prelude::*;

pub async fn update(mut control: Control) -> laravel::Result<Redirect> {
    update!(control { archived: true }).await?;
    Ok(redirect!(controls::show, &control))
}

pub async fn destroy(mut control: Control) -> laravel::Result<Redirect> {
    update!(control { archived: false }).await?;
    Ok(redirect!(controls::show, &control))
}

pub mod models {
    use super::*;
    use crate::models::StrategyModel;

    pub async fn update(control: Control, mut strategy_model: StrategyModel) -> laravel::Result<Redirect> {
        update!(strategy_model { archived: true }).await?;
        Ok(redirect!(controls::show, &control))
    }

    pub async fn destroy(control: Control, mut strategy_model: StrategyModel) -> laravel::Result<Redirect> {
        update!(strategy_model { archived: false }).await?;
        Ok(redirect!(controls::show, &control))
    }
}

pub mod conditions {
    use super::*;
    use crate::models::Condition;

    pub async fn update(control: Control, mut condition: Condition) -> laravel::Result<Redirect> {
        update!(condition { archived: true }).await?;
        Ok(redirect!(controls::show, &control))
    }

    pub async fn destroy(control: Control, mut condition: Condition) -> laravel::Result<Redirect> {
        update!(condition { archived: false }).await?;
        Ok(redirect!(controls::show, &control))
    }
}

pub mod variants {
    use super::*;
    use crate::models::EvaluationVariant;

    pub async fn update(control: Control, mut evaluation_variant: EvaluationVariant) -> laravel::Result<Redirect> {
        update!(evaluation_variant { archived: true }).await?;
        Ok(redirect!(controls::show, &control))
    }

    pub async fn destroy(control: Control, mut evaluation_variant: EvaluationVariant) -> laravel::Result<Redirect> {
        update!(evaluation_variant { archived: false }).await?;
        Ok(redirect!(controls::show, &control))
    }
}
