use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "prodgroup_all")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub pgrpid: i32,
    #[sea_orm(column_type = "String(StringLen::N(64))")]
    pub descr: String,
    pub deleted: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::rvitem_all::Entity")]
    RvitemAll,
}

impl Related<super::rvitem_all::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RvitemAll.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
