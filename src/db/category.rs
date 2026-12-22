use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, DatabaseConnection, EntityTrait, FromQueryResult,
    QuerySelect,
};
use serde::{Deserialize, Serialize};

use crate::{
    db::entities::{prelude::Prodgroup, prodgroup},
    error::Result,
};

#[derive(Debug, Serialize, Deserialize, FromQueryResult)]
pub struct Category {
    #[sea_orm(from_alias = "categoryId")]
    #[serde(rename = "categoryId")]
    pub id: i32,
    pub description: String,
}

pub async fn get_all_categories(db: &DatabaseConnection) -> Result<Vec<Category>> {
    let categories = Prodgroup::find()
        .select_only()
        .column_as(prodgroup::Column::Pgrpid, "categoryId")
        .column_as(prodgroup::Column::Descr, "description")
        .into_model::<Category>()
        .all(db)
        .await?;

    Ok(categories)
}

pub async fn find_category_by_id(
    category_id: i32,
    db: &DatabaseConnection,
) -> Result<Option<Category>> {
    let category = Prodgroup::find_by_id(category_id)
        .select_only()
        .column_as(prodgroup::Column::Pgrpid, "categoryId")
        .column_as(prodgroup::Column::Descr, "description")
        .into_model::<Category>()
        .one(db)
        .await?;

    Ok(category)
}

pub async fn insert_category(category: Category, db: &DatabaseConnection) -> Result<Category> {
    let new_category = prodgroup::ActiveModel {
        pgrpid: Set(category.id),
        descr: Set(category.description.to_string()),
    };

    let category = new_category.insert(db).await?;

    Ok(Category {
        id: category.pgrpid,
        description: category.descr,
    })
}
