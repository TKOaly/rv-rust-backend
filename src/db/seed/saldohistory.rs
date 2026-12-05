use sea_orm::{DatabaseTransaction, DbErr};

use super::{insert_missing, string_to_time};
use crate::db::entities::saldohistory::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            saldhistid: 1,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:00Z").into(),
            saldo: Some(506),
            difference: -380,
        },
        Model {
            saldhistid: 2,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:01Z").into(),
            saldo: Some(371),
            difference: -135,
        },
        Model {
            saldhistid: 3,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:04Z").into(),
            saldo: Some(1371),
            difference: 1000,
        },
        Model {
            saldhistid: 4,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:05Z").into(),
            saldo: Some(1208),
            difference: -163,
        },
        Model {
            saldhistid: 5,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:05Z").into(),
            saldo: Some(1209),
            difference: 1,
        },
        Model {
            saldhistid: 6,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:10Z").into(),
            saldo: Some(1046),
            difference: -163,
        },
        Model {
            saldhistid: 7,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:10Z").into(),
            saldo: Some(666),
            difference: -380,
        },
        Model {
            saldhistid: 8,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:13Z").into(),
            saldo: Some(766),
            difference: 100,
        },
        Model {
            saldhistid: 9,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:15Z").into(),
            saldo: Some(633),
            difference: -133,
        },
        Model {
            saldhistid: 10,
            userid: 1,
            time: string_to_time("2026-12-24T00:00:15Z").into(),
            saldo: Some(500),
            difference: -133,
        },
    ]
}
