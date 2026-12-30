use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Saldohistory::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Saldohistory::Saldhistid)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Saldohistory::Userid).integer().not_null())
                    .col(
                        ColumnDef::new(Saldohistory::Time)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Saldohistory::Saldo).integer().null())
                    .col(
                        ColumnDef::new(Saldohistory::Difference)
                            .integer()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Saldohistory::Table, Saldohistory::Userid)
                            .to(Rvperson::Table, Rvperson::Userid),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("IDX_SALDOHISTORY_TIME")
                    .table(Saldohistory::Table)
                    .col(Saldohistory::Time)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("IDX_SALDOHISTORY_SALDO")
                    .table(Saldohistory::Table)
                    .col(Saldohistory::Saldo)
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Itemhistory::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Itemhistory::Itemhistid)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(Itemhistory::Time)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Itemhistory::Count).integer().null())
                    .col(ColumnDef::new(Itemhistory::Actionid).integer().not_null())
                    .col(ColumnDef::new(Itemhistory::Itemid).integer().not_null())
                    .col(ColumnDef::new(Itemhistory::Userid).integer().not_null())
                    .col(ColumnDef::new(Itemhistory::Priceid1).integer().not_null())
                    .col(ColumnDef::new(Itemhistory::Priceid2).integer().null())
                    .col(ColumnDef::new(Itemhistory::Saldhistid).integer().null())
                    .col(
                        ColumnDef::new(Itemhistory::Itemhistid2)
                            .integer()
                            .null()
                            .unique_key(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Actionid)
                            .to(Action::Table, Action::Actionid),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Itemid)
                            .to(RvitemAll::Table, RvitemAll::Itemid),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Userid)
                            .to(Rvperson::Table, Rvperson::Userid),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Priceid1)
                            .to(Price::Table, Price::Priceid),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Priceid2)
                            .to(Price::Table, Price::Priceid),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Saldhistid)
                            .to(Saldohistory::Table, Saldohistory::Saldhistid),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Itemhistory::Table, Itemhistory::Itemhistid2)
                            .to(Itemhistory::Table, Itemhistory::Itemhistid),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("IDX_ITEMHISTORY_TIME")
                    .table(Itemhistory::Table)
                    .col(Itemhistory::Time)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if std::env::var("ENVIRONMENT").unwrap() != "Production" {
            manager
                .drop_table(
                    Table::drop()
                        .table(Itemhistory::Table)
                        .if_exists()
                        .to_owned(),
                )
                .await?;
            manager
                .drop_table(
                    Table::drop()
                        .table(Saldohistory::Table)
                        .if_exists()
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}

#[derive(DeriveIden)]
pub enum Itemhistory {
    #[sea_orm(iden = "ITEMHISTORY")]
    Table,
    Itemhistid,
    Time,
    Count,
    Actionid,
    Itemid,
    Userid,
    Priceid1,
    Priceid2,
    Saldhistid,
    Itemhistid2,
}

#[derive(DeriveIden)]
pub enum Saldohistory {
    #[sea_orm(iden = "SALDOHISTORY")]
    Table,
    Saldhistid,
    Userid,
    Time,
    Saldo,
    Difference,
}

#[derive(DeriveIden)]
enum Action {
    #[sea_orm(iden = "ACTION")]
    Table,
    Actionid,
}

#[derive(DeriveIden)]
enum RvitemAll {
    #[sea_orm(iden = "RVITEM_ALL")]
    Table,
    Itemid,
}

#[derive(DeriveIden)]
enum Rvperson {
    #[sea_orm(iden = "RVPERSON")]
    Table,
    Userid,
}

#[derive(DeriveIden)]
enum Price {
    #[sea_orm(iden = "PRICE")]
    Table,
    Priceid,
}
