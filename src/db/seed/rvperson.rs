//! Table `rvperson`: users. Passwords are bcrypt-hashed (cost 11) at seed time.

use sea_orm::{DatabaseTransaction, DbErr};

use super::{insert_missing, string_to_time};
use crate::db::entities::rvperson::{Entity, Model};
use crate::db::seed::rfid::{new_rfid_hash, old_rfid_hash};

pub async fn seed(txn: &DatabaseTransaction) -> Result<(), DbErr> {
    insert_missing::<Entity>(txn, rows()?).await
}

fn hash_password(password: &str) -> Result<String, DbErr> {
    bcrypt::hash(password, 11).map_err(|e| DbErr::Custom(format!("bcrypt failed: {e}")))
}

fn rows() -> Result<Vec<Model>, DbErr> {
    Ok(vec![
        Model {
            userid: 1,
            createdate: string_to_time("2026-12-24T00:00:00Z").into(),
            roleid: 2, // USER
            name: "normal_user".to_string(),
            univident: "user@example.com".to_string(),
            pass: hash_password("hunter2")?,
            saldo: 500,
            realname: Some("John Doe".to_string()),
            rfid: None,
            privacy_level: 0,
        },
        Model {
            userid: 2,
            createdate: string_to_time("2026-12-24T00:00:00Z").into(),
            roleid: 1, // ADMIN
            name: "admin_user".to_string(),
            univident: "admin@example.com".to_string(),
            pass: hash_password("admin123")?,
            saldo: 500,
            realname: Some("BOFH".to_string()),
            rfid: Some(new_rfid_hash("1234")?),
            privacy_level: 0,
        },
        Model {
            userid: 3,
            createdate: string_to_time("2026-02-20T00:00:00Z").into(),
            roleid: 2, // USER
            name: "user_2".to_string(),
            univident: "user2@example.com".to_string(),
            pass: hash_password("role2")?,
            saldo: -500,
            realname: Some("User Two".to_string()),
            rfid: None,
            privacy_level: 0,
        },
        Model {
            userid: 4,
            createdate: string_to_time("2026-01-14T00:00:00Z").into(),
            roleid: 2, // USER
            name: "user_3".to_string(),
            univident: "user3@example.com".to_string(),
            pass: hash_password("role2")?,
            saldo: 500,
            realname: Some("User Three".to_string()),
            rfid: Some(old_rfid_hash("4321")?),
            privacy_level: 0,
        },
        Model {
            userid: 5,
            createdate: string_to_time("2026-02-20T00:00:00Z").into(),
            roleid: 7, // INACTIVE
            name: "user_inactive".to_string(),
            univident: "inactive@example.com".to_string(),
            pass: hash_password("inactive")?,
            saldo: -1100,
            realname: Some("Inactive User".to_string()),
            rfid: Some(new_rfid_hash("999999")?),
            privacy_level: 0,
        },
    ])
}
