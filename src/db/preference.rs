use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, DatabaseConnection, EntityTrait, FromQueryResult,
    QuerySelect, TransactionTrait,
};
use serde::Serialize;

use crate::{
    db::entities::{preferences, prelude::Preferences},
    error::{AppError, Result},
};

#[derive(Debug, Serialize, FromQueryResult)]
pub struct Preference {
    pub key: String,
    pub value: String,
}

pub async fn get_all_preferences(db: &DatabaseConnection) -> Result<Vec<Preference>> {
    let preferences = Preferences::find()
        .select_only()
        .column(preferences::Column::Value)
        .column(preferences::Column::Key)
        .into_model::<Preference>()
        .all(db)
        .await?;

    Ok(preferences)
}

pub async fn find_preference_by_key(
    key: &str,
    db: &DatabaseConnection,
) -> Result<Option<Preference>> {
    let preference = Preferences::find_by_id(key)
        .select_only()
        .column(preferences::Column::Value)
        .column(preferences::Column::Key)
        .into_model::<Preference>()
        .one(db)
        .await?;

    Ok(preference)
}

pub async fn update_reference(
    key: &str,
    value: &str,
    db: &DatabaseConnection,
) -> Result<Preference> {
    let txn = db.begin().await?;

    let mut preference: preferences::ActiveModel = Preferences::find_by_id(key)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::NotFound("Preference does not exist".to_string()))?
        .into();

    preference.value = Set(value.to_string());
    let updated_preference = preference.update(&txn).await?;

    txn.commit().await?;

    Ok(Preference {
        key: updated_preference.key,
        value: updated_preference.value,
    })
}
