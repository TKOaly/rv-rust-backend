//! Table `price`: price rows per product barcode (~900 rows, loaded from data/price.json).
//! A row with `endtime = NULL` is the current price; older prices have an `endtime`.

use chrono::{DateTime, Utc};
use sea_orm::{DatabaseTransaction, DbErr};
use serde::Deserialize;

use super::insert_missing;
use crate::db::entities::price::{Entity, Model};

const JSON: &str = include_str!("data/price.json");

#[derive(Deserialize)]
struct PriceRow {
    priceid: i32,
    barcode: String,
    count: i32,
    buyprice: i32,
    sellprice: i32,
    itemid: i32,
    userid: i32,
    starttime: DateTime<Utc>,
    endtime: Option<DateTime<Utc>>,
}

impl From<PriceRow> for Model {
    fn from(row: PriceRow) -> Self {
        Model {
            priceid: row.priceid,
            barcode: row.barcode,
            count: row.count,
            buyprice: row.buyprice,
            sellprice: row.sellprice,
            itemid: row.itemid,
            userid: row.userid,
            starttime: Some(row.starttime.into()),
            endtime: row.endtime.map(Into::into),
        }
    }
}

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()?).await
}

fn rows() -> Result<Vec<Model>, DbErr> {
    let rows: Vec<PriceRow> =
        serde_json::from_str(JSON).map_err(|e| DbErr::Custom(format!("data/price.json: {e}")))?;
    Ok(rows.into_iter().map(Model::from).collect())
}
