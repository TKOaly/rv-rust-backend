use sea_orm::{DatabaseTransaction, DbErr};

use super::{insert_missing, string_to_time};
use crate::db::entities::itemhistory::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            itemhistid: 1,
            time: string_to_time("2026-12-24T00:00:00Z").into(),
            count: Some(101),
            itemid: 1750,
            userid: 1,
            actionid: 5,
            priceid1: 822,
            priceid2: None,
            saldhistid: Some(1),
            itemhistid2: None,
        },
        Model {
            itemhistid: 2,
            time: string_to_time("2026-12-24T00:00:01Z").into(),
            count: Some(100),
            itemid: 1800,
            userid: 1,
            actionid: 5,
            priceid1: 877,
            priceid2: None,
            saldhistid: Some(2),
            itemhistid2: None,
        },
        // admin changed sellprice
        Model {
            itemhistid: 3,
            time: string_to_time("2026-12-24T00:00:02Z").into(),
            count: Some(100),
            itemid: 1800,
            userid: 2,
            actionid: 7,
            priceid1: 877,
            priceid2: Some(899),
            saldhistid: None,
            itemhistid2: None,
        },
        Model {
            itemhistid: 4,
            time: string_to_time("2026-12-24T00:00:05Z").into(),
            count: Some(101),
            itemid: 1756,
            userid: 1,
            actionid: 5,
            priceid1: 827,
            priceid2: None,
            saldhistid: Some(4),
            itemhistid2: None,
        },
        // two different products bought at the same time
        Model {
            itemhistid: 5,
            time: string_to_time("2026-12-24T00:00:10Z").into(),
            count: Some(100),
            itemid: 1756,
            userid: 1,
            actionid: 5,
            priceid1: 827,
            priceid2: None,
            saldhistid: Some(6),
            itemhistid2: None,
        },
        Model {
            itemhistid: 6,
            time: string_to_time("2026-12-24T00:00:10Z").into(),
            count: Some(100),
            itemid: 1750,
            userid: 1,
            actionid: 5,
            priceid1: 822,
            priceid2: None,
            saldhistid: Some(7),
            itemhistid2: None,
        },
        // two same products bought at the same time
        Model {
            itemhistid: 7,
            time: string_to_time("2026-12-24T00:00:15Z").into(),
            count: Some(101),
            itemid: 1772,
            userid: 1,
            actionid: 5,
            priceid1: 847,
            priceid2: None,
            saldhistid: Some(9),
            itemhistid2: None,
        },
        Model {
            itemhistid: 8,
            time: string_to_time("2026-12-24T00:00:15Z").into(),
            count: Some(100),
            itemid: 1772,
            userid: 1,
            actionid: 5,
            priceid1: 847,
            priceid2: None,
            saldhistid: Some(10),
            itemhistid2: None,
        },
    ]
}
