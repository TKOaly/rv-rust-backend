use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    FromQueryResult, QueryFilter, QuerySelect, TransactionTrait, sea_query::Expr,
};
use serde::{Deserialize, Serialize};

use crate::{
    db::entities::{
        prelude::{Price, Prodgroup, ProdgroupAll, Rvitem},
        price, prodgroup, prodgroup_all, rvitem,
    },
    error::{AppError, Result},
};

#[derive(Debug, Serialize, Deserialize, FromQueryResult)]
pub struct Category {
    #[sea_orm(from_alias = "categoryId")]
    #[serde(rename = "categoryId")]
    pub id: i32,
    pub description: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedCategory {
    pub deleted_category: Category,
    pub moved_products: Vec<String>,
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

pub async fn update_category(
    category_id: i32,
    description: &str,
    db: &DatabaseConnection,
) -> Result<Category> {
    let category = Prodgroup::find_by_id(category_id).one(db).await?;

    let mut category: prodgroup::ActiveModel = match category {
        Some(c) => c.into(),
        None => {
            tracing::error!("Cannot find category by id {category_id} from database");
            return Err(AppError::NotFound("Category does not exist".to_string()));
        }
    };

    category.descr = Set(description.to_string());
    let category = category.update(db).await?;

    Ok(Category {
        id: category.pgrpid,
        description: category.descr,
    })
}

pub async fn delete_category(
    category_id: i32,
    default_category_id: i32,
    db: &DatabaseConnection,
) -> Result<DeletedCategory> {
    let txn = db.begin().await?;

    let moved_products: Vec<String> = Rvitem::find()
        .left_join(Price)
        .select_only()
        .column(price::Column::Barcode)
        .filter(rvitem::Column::Pgrpid.eq(category_id))
        .into_tuple()
        .all(&txn)
        .await?;

    Rvitem::update_many()
        .col_expr(rvitem::Column::Pgrpid, Expr::value(default_category_id))
        .filter(rvitem::Column::Pgrpid.eq(category_id))
        .exec_with_returning(&txn)
        .await?;

    let category = ProdgroupAll::find_by_id(category_id).one(db).await?;

    let mut category: prodgroup_all::ActiveModel = match category {
        Some(c) => c.into(),
        None => {
            tracing::error!("Cannot find category by id {category_id} from database");
            return Err(AppError::NotFound("Category does not exist".to_string()));
        }
    };

    category.deleted = Set(true);
    let deleted_category = category.update(db).await?;

    txn.commit().await?;

    Ok(DeletedCategory {
        deleted_category: Category {
            id: deleted_category.pgrpid,
            description: deleted_category.descr,
        },
        moved_products,
    })
}
