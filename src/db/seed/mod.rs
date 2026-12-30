use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, EntityTrait,
    IntoActiveModel, TransactionTrait,
};

pub mod action;
pub mod itemhistory;
pub mod personhist;
pub mod preferences;
pub mod price;
pub mod prodgroup;
mod rfid;
pub mod role;
pub mod rvbox;
pub mod rvitem;
pub mod rvperson;
pub mod saldohistory;

pub async fn run(db: &DatabaseConnection) -> Result<(), DbErr> {
    let txn = db.begin().await?;

    role::seed(&txn).await?;
    prodgroup::seed(&txn).await?;
    action::seed(&txn).await?;
    preferences::seed(&txn).await?;

    rvperson::seed(&txn).await?;
    rvitem::seed(&txn).await?;
    price::seed(&txn).await?;
    rvbox::seed(&txn).await?;

    saldohistory::seed(&txn).await?;
    itemhistory::seed(&txn).await?;
    personhist::seed(&txn).await?;
    reset_id_sequences(&txn).await?;

    txn.commit().await
}

pub(crate) async fn insert_missing<E>(
    txn: &DatabaseTransaction,
    models: Vec<E::Model>,
) -> Result<(), DbErr>
where
    E: EntityTrait,
    E::Model: IntoActiveModel<E::ActiveModel> + Clone,
    E::ActiveModel: ActiveModelTrait<Entity = E> + Send,
{
    for chunk in models.chunks(500) {
        let rows: Vec<E::ActiveModel> = chunk
            .iter()
            .cloned()
            .map(|m| m.into_active_model().reset_all())
            .collect();
        E::insert_many(rows)
            .on_conflict_do_nothing()
            .exec(txn)
            .await?;
    }
    Ok(())
}

pub(crate) fn string_to_time(s: &str) -> DateTime<Utc> {
    s.parse()
        .unwrap_or_else(|e| panic!("bad timestamp {s:?} in seed data: {e}"))
}

async fn reset_id_sequences(db: &DatabaseTransaction) -> Result<(), DbErr> {
    const SERIAL_COLUMNS: [(&str, &str); 9] = [
        ("ROLE", "roleid"),
        ("PRODGROUP_ALL", "pgrpid"),
        ("ACTION", "actionid"),
        ("RVPERSON", "userid"),
        ("RVITEM_ALL", "itemid"),
        ("PRICE", "priceid"),
        ("SALDOHISTORY", "saldhistid"),
        ("ITEMHISTORY", "itemhistid"),
        ("PERSONHIST", "pershistid"),
    ];
    for (table, column) in SERIAL_COLUMNS {
        db.execute_unprepared(&format!(
            r#"SELECT setval(pg_get_serial_sequence('"{table}"', '{column}'), COALESCE(MAX({column}), 0) + 1, false) FROM "{table}""#
        ))
        .await?;
    }
    Ok(())
}
