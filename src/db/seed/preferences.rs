//! Table `preferences`: key/value settings.

use sea_orm::{DatabaseTransaction, DbErr};

use super::insert_missing;
use crate::db::entities::preferences::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            key: "globalDefaultMargin".to_string(),
            value: "0.05".to_string(),
        },
        Model {
            key: "defaultProductCategory".to_string(),
            value: "0".to_string(),
        },
    ]
}
