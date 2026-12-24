use super::controls;
use crate::models::Control;
use laravel::model::update;
use laravel::prelude::*;

pub async fn update(control: Control) -> laravel::Result<Redirect> {
    set_archived(control, true).await
}

pub async fn destroy(control: Control) -> laravel::Result<Redirect> {
    set_archived(control, false).await
}

async fn set_archived(control: Control, archived: bool) -> laravel::Result<Redirect> {
    let target = Control::query().filter(Control::id.eq(control.id) & Control::archived.ne(archived));
    update!(target { archived, revision += 1 }).await?;
    Ok(redirect!(controls::show, &control))
}

pub mod models {
    use super::*;
    use crate::models::StrategyModel;

    pub async fn update(control: Control, strategy_model: StrategyModel) -> laravel::Result<Redirect> {
        set_archived(control, strategy_model, true).await
    }

    pub async fn destroy(control: Control, strategy_model: StrategyModel) -> laravel::Result<Redirect> {
        set_archived(control, strategy_model, false).await
    }

    async fn set_archived(
        control: Control,
        strategy_model: StrategyModel,
        archived: bool,
    ) -> laravel::Result<Redirect> {
        let target = control
            .models()
            .filter(StrategyModel::id.eq(strategy_model.id) & StrategyModel::archived.ne(archived));
        update!(target { archived, revision += 1 }).await?;
        Ok(redirect!(controls::show, &control))
    }
}

pub mod conditions {
    use super::*;
    use crate::models::Condition;

    pub async fn update(control: Control, condition: Condition) -> laravel::Result<Redirect> {
        set_archived(control, condition, true).await
    }

    pub async fn destroy(control: Control, condition: Condition) -> laravel::Result<Redirect> {
        set_archived(control, condition, false).await
    }

    async fn set_archived(control: Control, condition: Condition, archived: bool) -> laravel::Result<Redirect> {
        let target = control
            .conditions()
            .filter(Condition::id.eq(condition.id) & Condition::archived.ne(archived));
        update!(target { archived, revision += 1 }).await?;
        Ok(redirect!(controls::show, &control))
    }
}

pub mod variants {
    use super::*;
    use crate::models::EvaluationVariant;

    pub async fn update(control: Control, evaluation_variant: EvaluationVariant) -> laravel::Result<Redirect> {
        set_archived(control, evaluation_variant, true).await
    }

    pub async fn destroy(control: Control, evaluation_variant: EvaluationVariant) -> laravel::Result<Redirect> {
        set_archived(control, evaluation_variant, false).await
    }

    async fn set_archived(
        control: Control,
        evaluation_variant: EvaluationVariant,
        archived: bool,
    ) -> laravel::Result<Redirect> {
        let target = control
            .variants()
            .filter(EvaluationVariant::id.eq(evaluation_variant.id) & EvaluationVariant::archived.ne(archived));
        update!(target { archived, revision += 1 }).await?;
        Ok(redirect!(controls::show, &control))
    }
}
