use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        manager
            .create_table(
                Table::create()
                    .table(ProdgroupAll::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(ProdgroupAll::Pgrpid)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(ProdgroupAll::Descr)
                            .string_len(64)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(ProdgroupAll::Deleted)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared(
            "CREATE VIEW prodgroup AS SELECT * FROM prodgroup_all WHERE deleted IS FALSE",
        )
        .await?;

        manager
            .create_table(
                Table::create()
                    .table(RvitemAll::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(RvitemAll::Itemid)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(RvitemAll::Pgrpid)
                            .integer()
                            .unsigned()
                            .not_null(),
                    )
                    .col(ColumnDef::new(RvitemAll::Descr).string_len(64).not_null())
                    .col(
                        ColumnDef::new(RvitemAll::Deleted)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(RvitemAll::Table, RvitemAll::Pgrpid)
                            .to(ProdgroupAll::Table, ProdgroupAll::Pgrpid),
                    )
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared(
            "CREATE VIEW rvitem AS SELECT * FROM rvitem_all WHERE deleted IS FALSE",
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if std::env::var("ENVIRONMENT").unwrap() != "Production" {
            let db = manager.get_connection();
            db.execute_unprepared("DROP VIEW IF EXISTS rvitem")
                .await?;
            db.execute_unprepared("DROP VIEW IF EXISTS prodgroup")
                .await?;

            manager
                .drop_table(Table::drop().table(RvitemAll::Table).if_exists().to_owned())
                .await?;

            manager
                .drop_table(
                    Table::drop()
                        .table(ProdgroupAll::Table)
                        .if_exists()
                        .to_owned(),
                )
                .await?;
        }

        Ok(())
    }
}

#[derive(DeriveIden)]
pub enum ProdgroupAll {
    #[sea_orm(iden = "prodgroup_all")]
    Table,
    Pgrpid,
    Descr,
    Deleted,
}

#[derive(DeriveIden)]
pub enum RvitemAll {
    #[sea_orm(iden = "rvitem_all")]
    Table,
    Itemid,
    Pgrpid,
    Descr,
    Deleted,
}
