//! Table `rvitem`: products (~900 rows, loaded from data/rvitem.json).

use sea_orm::{DatabaseTransaction, DbErr};
use serde::Deserialize;

use super::insert_missing;
use crate::db::entities::rvitem::{Entity, Model};

const JSON: &str = include_str!("data/rvitem.json");

#[derive(Deserialize)]
struct RvitemRow {
    itemid: i32,
    descr: String,
    pgrpid: i32,
}

impl From<RvitemRow> for Model {
    fn from(r: RvitemRow) -> Self {
        Model {
            itemid: r.itemid,
            descr: r.descr,
            pgrpid: r.pgrpid,
        }
    }
}

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()?).await
}

fn rows() -> Result<Vec<Model>, DbErr> {
    let rows: Vec<RvitemRow> =
        serde_json::from_str(JSON).map_err(|e| DbErr::Custom(format!("data/rvitem.json: {e}")))?;
    Ok(rows.into_iter().map(Model::from).collect())
}
