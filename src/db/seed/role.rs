//! Table `role`: user roles.

use sea_orm::{DatabaseTransaction, DbErr};

use super::insert_missing;
use crate::db::entities::role::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            roleid: 1,
            role: "ADMIN".to_string(),
        },
        Model {
            roleid: 2,
            role: "USER".to_string(),
        },
        Model {
            roleid: 7,
            role: "INACTIVE".to_string(),
        },
    ]
}
