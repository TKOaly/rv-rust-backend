//! Table `rvbox`: boxes (a box barcode contains `itemcount` items with `itembarcode`).

use sea_orm::{DatabaseTransaction, DbErr};

use super::insert_missing;
use crate::db::entities::rvbox::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            barcode: "01766752".to_string(),
            itembarcode: "7314660003114".to_string(),
            itemcount: 30,
        },
        Model {
            barcode: "01880335".to_string(),
            itembarcode: "7310040034501".to_string(),
            itemcount: 18,
        },
        Model {
            barcode: "00101011".to_string(),
            itembarcode: "8855702006834".to_string(),
            itemcount: 10,
        },
        Model {
            barcode: "1063471342870".to_string(),
            itembarcode: "4740098010166".to_string(),
            itemcount: 8,
        },
        Model {
            barcode: "12342341".to_string(),
            itembarcode: "4740098010166".to_string(),
            itemcount: 12,
        },
        Model {
            barcode: "8810337568652".to_string(),
            itembarcode: "4740098010166".to_string(),
            itemcount: 15,
        },
        Model {
            barcode: "29465145545002344".to_string(),
            itembarcode: "4740098010166".to_string(),
            itemcount: 20,
        },
        Model {
            barcode: "6487345453243".to_string(),
            itembarcode: "4740098010166".to_string(),
            itemcount: 24,
        },
    ]
}
