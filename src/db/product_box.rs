use chrono::Utc;
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, FromQueryResult, JoinType,
    QueryFilter, QuerySelect, RelationDef, Select, TransactionTrait,
    sea_query::{Expr, extension::postgres::PgExpr},
};
use serde::Serialize;

use crate::{
    db::{
        actions::Actions,
        category::Category,
        entities::{
            boxhistory, itemhistory,
            prelude::{Price, Rvbox},
            price, prodgroup, rvbox, rvitem,
        },
        product::Product,
    },
    error::{AppError, Result},
};

#[derive(FromQueryResult)]
struct BoxRow {
    barcode: String,
    itemcount: i32,
    itembarcode: String,
    descr: Option<String>,
    pgrpid: Option<i32>,
    pgrpdescr: Option<String>,
    buyprice: i32,
    sellprice: i32,
    count: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductBox {
    pub box_barcode: String,
    pub items_per_box: i32,
    pub product: Product,
}

impl From<BoxRow> for ProductBox {
    fn from(row: BoxRow) -> Self {
        Self {
            box_barcode: row.barcode,
            items_per_box: row.itemcount,
            product: Product {
                barcode: row.itembarcode,
                name: row.descr.unwrap_or_default(),
                category: Category {
                    id: row.pgrpid.unwrap_or(0),
                    description: row
                        .pgrpdescr
                        .unwrap_or("DEFAULT GROUP, NO DEFINITION".to_string()),
                },
                buy_price: row.buyprice,
                sell_price: row.sellprice,
                stock: row.count,
            },
        }
    }
}

fn box_price() -> RelationDef {
    rvbox::Entity::belongs_to(price::Entity)
        .from(rvbox::Column::Itembarcode)
        .to(price::Column::Barcode)
        .into()
}

fn price_item() -> RelationDef {
    price::Entity::belongs_to(rvitem::Entity)
        .from(price::Column::Itemid)
        .to(rvitem::Column::Itemid)
        .into()
}

fn item_group() -> RelationDef {
    rvitem::Entity::belongs_to(prodgroup::Entity)
        .from(rvitem::Column::Pgrpid)
        .to(prodgroup::Column::Pgrpid)
        .into()
}

fn box_query() -> Select<rvbox::Entity> {
    Rvbox::find()
        .join(JoinType::InnerJoin, box_price())
        .join(JoinType::LeftJoin, price_item())
        .join(JoinType::LeftJoin, item_group())
        .select_only()
        .column(rvbox::Column::Barcode)
        .column(rvbox::Column::Itemcount)
        .column(rvbox::Column::Itembarcode)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrpdescr")
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(price::Column::Endtime.is_null())
}

pub async fn search_boxes(query: &str, db: &DatabaseConnection) -> Result<Vec<ProductBox>> {
    let like = format!("%{}%", query);

    let rows = box_query()
        .filter(
            Condition::any()
                .add(Expr::col((rvitem::Entity, rvitem::Column::Descr)).ilike(&like))
                .add(Expr::col((price::Entity, price::Column::Barcode)).ilike(&like))
                .add(Expr::col((rvbox::Entity, rvbox::Column::Barcode)).ilike(&like)),
        )
        .into_model::<BoxRow>()
        .all(db)
        .await?;

    Ok(rows.into_iter().map(ProductBox::from).collect())
}

pub async fn get_boxes(
    item_barcode: Option<&str>,
    db: &DatabaseConnection,
) -> Result<Vec<ProductBox>> {
    let mut query = box_query();

    if let Some(item_barcode) = item_barcode {
        query = query.filter(rvbox::Column::Itembarcode.eq(item_barcode));
    }

    let rows = query.into_model::<BoxRow>().all(db).await?;

    Ok(rows.into_iter().map(ProductBox::from).collect())
}

pub async fn find_by_box_barcode(
    box_barcode: &str,
    db: &DatabaseConnection,
) -> Result<Option<ProductBox>> {
    let row = box_query()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .into_model::<BoxRow>()
        .one(db)
        .await?;

    Ok(row.map(ProductBox::from))
}

pub async fn insert_box(
    box_barcode: &str,
    product_barcode: &str,
    items_per_box: i32,
    user_id: i32,
    db: &DatabaseConnection,
) -> Result<ProductBox> {
    let txn = db.begin().await?;
    let now = Utc::now();

    rvbox::ActiveModel {
        barcode: Set(box_barcode.to_string()),
        itembarcode: Set(product_barcode.to_string()),
        itemcount: Set(items_per_box),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let price = Price::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(product_barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find product price")))?;

    boxhistory::ActiveModel {
        time: Set(now.into()),
        barcode: Set(box_barcode.to_string()),
        itemid: Set(Some(price.itemid)),
        itemcount: Set(Some(items_per_box)),
        userid: Set(user_id),
        actionid: Set(Actions::BoxCreated.into()),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let row = box_query()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .into_model::<BoxRow>()
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find box")))?;

    txn.commit().await?;
    Ok(row.into())
}

pub async fn update_box(
    box_barcode: &str,
    product_barcode: Option<String>,
    items_per_box: Option<i32>,
    user_id: i32,
    db: &DatabaseConnection,
) -> Result<ProductBox> {
    let txn = db.begin().await?;
    let now = Utc::now();

    let existing = Rvbox::find()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::NotFound("Box does not exist.".to_string()))?;

    let mut active_box: rvbox::ActiveModel = existing.into();
    if let Some(product_barcode) = product_barcode {
        active_box.itembarcode = Set(product_barcode);
    }

    if let Some(items_per_box) = items_per_box {
        active_box.itemcount = Set(items_per_box);
    }

    let updated = active_box.update(&txn).await?;

    let price = Price::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(updated.itembarcode.clone()))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find product price")))?;

    boxhistory::ActiveModel {
        time: Set(now.into()),
        barcode: Set(updated.barcode),
        itemid: Set(Some(price.itemid)),
        itemcount: Set(Some(updated.itemcount)),
        userid: Set(user_id),
        actionid: Set(Actions::ChangedBoxItemCount.into()),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let row = box_query()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .into_model::<BoxRow>()
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find box")))?;

    txn.commit().await?;
    Ok(row.into())
}

pub async fn delete_box(box_barcode: &str, db: &DatabaseConnection) -> Result<Option<ProductBox>> {
    let txn = db.begin().await?;

    let row = box_query()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .into_model::<BoxRow>()
        .one(&txn)
        .await?;

    let row = match row {
        None => return Ok(None),
        Some(r) => r,
    };

    Rvbox::delete_many()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .exec(&txn)
        .await?;

    txn.commit().await?;
    Ok(Some(row.into()))
}

pub async fn buy_in(
    box_barcode: &str,
    box_count: i32,
    user_id: i32,
    db: &DatabaseConnection,
) -> Result<i32> {
    let txn = db.begin().await?;

    let found = Rvbox::find()
        .filter(rvbox::Column::Barcode.eq(box_barcode))
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::NotFound("Box does not exist.".to_string()))?;

    let price = Price::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(found.itembarcode))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find product price")))?;

    let new_stock = price.count + found.itemcount * box_count;
    let price_id = price.priceid;
    let product_id = price.itemid;

    let mut active_price: price::ActiveModel = price.into();
    active_price.count = Set(new_stock);
    active_price.update(&txn).await?;

    let now = Utc::now();

    itemhistory::ActiveModel {
        time: Set(now.into()),
        count: Set(Some(new_stock)),
        actionid: Set(Actions::ProductBuyIn.into()),
        itemid: Set(product_id),
        userid: Set(user_id),
        priceid1: Set(price_id),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    txn.commit().await?;
    Ok(new_stock)
}
