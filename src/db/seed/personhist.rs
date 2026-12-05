//! Table `personhist`: user events (here: deposits, actionid 17).

use sea_orm::{DatabaseTransaction, DbErr};

use super::{insert_missing, string_to_time};
use crate::db::entities::personhist::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            pershistid: 1,
            time: string_to_time("2026-12-24T00:00:04Z").into(),
            ipaddress: None,
            actionid: 17,
            userid1: 1,
            userid2: 1,
            saldhistid: Some(3),
        },
        Model {
            pershistid: 2,
            time: string_to_time("2026-12-24T00:00:05Z").into(),
            ipaddress: None,
            actionid: 17,
            userid1: 1,
            userid2: 1,
            saldhistid: Some(5),
        },
        Model {
            pershistid: 3,
            time: string_to_time("2026-12-24T00:00:12Z").into(),
            ipaddress: None,
            actionid: 17,
            userid1: 1,
            userid2: 1,
            saldhistid: Some(8),
        },
    ]
}
