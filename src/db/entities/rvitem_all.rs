use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "rvitem_all")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub itemid: i32,
    pub pgrpid: i32,
    #[sea_orm(column_type = "String(StringLen::N(64))")]
    pub descr: String,
    pub deleted: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::prodgroup_all::Entity",
        from = "Column::Pgrpid",
        to = "super::prodgroup_all::Column::Pgrpid"
    )]
    ProdgroupAll,
}

impl Related<super::prodgroup_all::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ProdgroupAll.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
