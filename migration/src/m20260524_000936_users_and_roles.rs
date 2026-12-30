use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Role::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Role::Roleid)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Role::Role).string_len(32).not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Rvperson::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Rvperson::Userid)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(Rvperson::Createdate)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(ColumnDef::new(Rvperson::Roleid).integer().not_null())
                    .col(ColumnDef::new(Rvperson::Name).string_len(64).not_null())
                    .col(
                        ColumnDef::new(Rvperson::Univident)
                            .string_len(128)
                            .not_null(),
                    )
                    .col(ColumnDef::new(Rvperson::Pass).string_len(100).not_null())
                    .col(
                        ColumnDef::new(Rvperson::Saldo)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(ColumnDef::new(Rvperson::Realname).string_len(128).null())
                    .col(ColumnDef::new(Rvperson::Rfid).text().null())
                    .col(
                        ColumnDef::new(Rvperson::PrivacyLevel)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Rvperson::Table, Rvperson::Roleid)
                            .to(Role::Table, Role::Roleid),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("IDX_RVPERSON_NAME")
                    .table(Rvperson::Table)
                    .col(Rvperson::Name)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("UQ_RVPERSON_NAME")
                    .table(Rvperson::Table)
                    .col(Rvperson::Name)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("UQ_RVPERSON_UNIVIDENT")
                    .table(Rvperson::Table)
                    .col(Rvperson::Univident)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("UQ_RVPERSON_RFID")
                    .table(Rvperson::Table)
                    .col(Rvperson::Rfid)
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if std::env::var("ENVIRONMENT").unwrap() != "Production" {
            manager
                .drop_table(Table::drop().table(Rvperson::Table).if_exists().to_owned())
                .await?;

            manager
                .drop_table(Table::drop().table(Role::Table).if_exists().to_owned())
                .await?;
        }

        Ok(())
    }
}

#[derive(DeriveIden)]
pub enum Role {
    #[sea_orm(iden = "ROLE")]
    Table,
    Roleid,
    Role,
}

#[derive(DeriveIden)]
pub enum Rvperson {
    #[sea_orm(iden = "RVPERSON")]
    Table,
    Userid,
    Createdate,
    Roleid,
    Name,
    Univident,
    Pass,
    Saldo,
    Realname,
    Rfid,
    PrivacyLevel,
}
