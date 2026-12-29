//! Table `prodgroup`: product groups used by rvitem.pgrpid.

use sea_orm::{DatabaseTransaction, DbErr};

use super::insert_missing;
use crate::db::entities::prodgroup::{Entity, Model};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()).await
}

fn rows() -> Vec<Model> {
    vec![
        Model {
            pgrpid: 0,
            descr: "DEFAULT GROUP, NO DEFINITION".to_string(),
        },
        Model {
            pgrpid: 1,
            descr: "Drinks, soda with bottle return".to_string(),
        },
        Model {
            pgrpid: 2,
            descr: "Drinks, soda with can return".to_string(),
        },
        Model {
            pgrpid: 3,
            descr: "Drinks, juices".to_string(),
        },
        Model {
            pgrpid: 4,
            descr: "Drinks, soda without can return".to_string(),
        },
        Model {
            pgrpid: 10,
            descr: "Sweets, chocolate".to_string(),
        },
        Model {
            pgrpid: 11,
            descr: "Sweets, other".to_string(),
        },
        Model {
            pgrpid: 12,
            descr: "Sweets, ice creams".to_string(),
        },
        Model {
            pgrpid: 20,
            descr: "Food, pizzas".to_string(),
        },
        Model {
            pgrpid: 21,
            descr: "Food, noodles".to_string(),
        },
        Model {
            pgrpid: 22,
            descr: "Food, dairy".to_string(),
        },
        Model {
            pgrpid: 23,
            descr: "Food, salty snacks (beef jerky, potato chips etc.".to_string(),
        },
        Model {
            pgrpid: 24,
            descr: "Food, other (meat pies etc.)".to_string(),
        },
        Model {
            pgrpid: 30,
            descr: "Hot liquids, coffee".to_string(),
        },
        Model {
            pgrpid: 31,
            descr: "Hot liquids, tea".to_string(),
        },
        Model {
            pgrpid: 32,
            descr: "Hot liquids, hot chocolate".to_string(),
        },
        Model {
            pgrpid: 80,
            descr: "Bottle return (negative price)".to_string(),
        },
        Model {
            pgrpid: 81,
            descr: "Can return (negative price)".to_string(),
        },
        Model {
            pgrpid: 90,
            descr: "Seasonal products (kinder-eggs, chocolate santa claus etc".to_string(),
        },
        Model {
            pgrpid: 65535,
            descr: "OBSOLETED (do not show)".to_string(),
        },
    ]
}
