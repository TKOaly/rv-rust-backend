use sea_orm::{DatabaseTransaction, DbErr};

use super::insert_missing;
use crate::db::entities::action::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            action: "ITEM CREATED".to_string(),
            actionid: 1,
        },
        Model {
            action: "CHANGED DESCRIPTION".to_string(),
            actionid: 2,
        },
        Model {
            action: "CHANGED WEIGHT".to_string(),
            actionid: 3,
        },
        Model {
            action: "CHANGED PRODUCT GROUP".to_string(),
            actionid: 4,
        },
        Model {
            action: "BOUGHT BY".to_string(),
            actionid: 5,
        },
        Model {
            action: "CHANGED BUYPRICE".to_string(),
            actionid: 6,
        },
        Model {
            action: "CHANGED SELLPRICE".to_string(),
            actionid: 7,
        },
        Model {
            action: "CHANGED COUNT OR INVENTORIED BUT NOT BOUGHT".to_string(),
            actionid: 8,
        },
        Model {
            action: "USER CREATED".to_string(),
            actionid: 9,
        },
        Model {
            action: "LOGGED IN".to_string(),
            actionid: 10,
        },
        Model {
            action: "LOGGED OUT".to_string(),
            actionid: 11,
        },
        Model {
            action: "LOGIN FAILED".to_string(),
            actionid: 12,
        },
        Model {
            action: "FAILED PASSWORD CHANGE".to_string(),
            actionid: 13,
        },
        Model {
            action: "ADMIN CHANGED PASSWORD".to_string(),
            actionid: 14,
        },
        Model {
            action: "SELF CHANGED PASSWORD".to_string(),
            actionid: 15,
        },
        Model {
            action: "WITHDREW MONEY".to_string(),
            actionid: 16,
        },
        Model {
            action: "DEPOSITED MONEY".to_string(),
            actionid: 17,
        },
        Model {
            action: "CHANGED ROLE".to_string(),
            actionid: 18,
        },
        Model {
            action: "CHANGED NAME".to_string(),
            actionid: 19,
        },
        Model {
            action: "CHANGED UNIVIDENT".to_string(),
            actionid: 20,
        },
        Model {
            action: "CHANGED BUZZERLIMIT".to_string(),
            actionid: 21,
        },
        Model {
            action: "CHANGED FGCOLOR".to_string(),
            actionid: 22,
        },
        Model {
            action: "CHANGED BGCOLOR".to_string(),
            actionid: 23,
        },
        Model {
            action: "BOX CREATED".to_string(),
            actionid: 24,
        },
        Model {
            action: "CHANGED BOX ITEM COUNT".to_string(),
            actionid: 25,
        },
        Model {
            action: "DEPOSITED MONEY CASH".to_string(),
            actionid: 26,
        },
        Model {
            action: "DEPOSITED MONEY BANKTRANSFER".to_string(),
            actionid: 27,
        },
        Model {
            action: "PRODUCT RETURNED".to_string(),
            actionid: 28,
        },
        Model {
            action: "PRODUCT BUY-IN".to_string(),
            actionid: 29,
        },
    ]
}
