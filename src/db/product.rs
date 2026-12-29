use chrono::{DateTime, FixedOffset, Utc};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, FromQueryResult, ModelTrait,
    QueryFilter, QueryOrder, QuerySelect, QueryTrait, TransactionTrait,
    sea_query::{Expr, extension::postgres::PgExpr},
};
use serde::Serialize;

use crate::{
    db::{
        actions::Actions,
        category::Category,
        entities::{
            itemhistory,
            prelude::{Itemhistory, Price, Prodgroup, Rvitem, RvitemAll, Rvperson, Saldohistory},
            price, prodgroup, rvitem, rvitem_all, rvperson, saldohistory,
        },
    },
    error::{AppError, Result},
    routes::admin::product::{AddProductRequest, UpdateProductRequest},
};

#[derive(Clone, FromQueryResult)]
struct ProductRow {
    barcode: String,
    descr: String,
    pgrpid: Option<i32>,
    pgrdescr: Option<String>,
    count: i32,
    buyprice: i32,
    sellprice: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub barcode: String,
    pub name: String,
    pub category: Category,
    pub buy_price: i32,
    pub sell_price: i32,
    pub stock: i32,
}

impl From<ProductRow> for Product {
    fn from(row: ProductRow) -> Self {
        Self {
            barcode: row.barcode,
            name: row.descr,
            category: Category {
                id: row.pgrpid.unwrap_or(0),
                description: row
                    .pgrdescr
                    .unwrap_or("DEFAULT GROUP, NO DEFINITION".to_string()),
            },
            buy_price: row.buyprice,
            sell_price: row.sellprice,
            stock: row.count,
        }
    }
}

#[derive(Serialize, FromQueryResult)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseEvent {
    pub id: i32,
    pub time: DateTime<Utc>,
    pub price: i32,
    pub balance_after: i32,
    pub stock_after: i32,
}

pub async fn search_products(query: &str, db: &DatabaseConnection) -> Result<Vec<Product>> {
    let like = format!("%{}%", query);

    let rows = Rvitem::find()
        .right_join(Price)
        .left_join(Prodgroup)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrdescr")
        .column(price::Column::Barcode)
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(
            Condition::all().add(price::Column::Endtime.is_null()).add(
                Condition::any()
                    .add(rvitem::Column::Descr.ilike(&like))
                    .add(price::Column::Barcode.ilike(&like)),
            ),
        )
        .into_model::<ProductRow>()
        .all(db)
        .await?;

    Ok(rows.iter().map(|r| Product::from(r.clone())).collect())
}

pub async fn get_products(db: &DatabaseConnection) -> Result<Vec<Product>> {
    let rows = Rvitem::find()
        .right_join(Price)
        .left_join(Prodgroup)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrdescr")
        .column(price::Column::Barcode)
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(Condition::all().add(price::Column::Endtime.is_null()))
        .into_model::<ProductRow>()
        .all(db)
        .await?;

    Ok(rows.iter().map(|r| Product::from(r.clone())).collect())
}

pub async fn find_by_barcode(barcode: &str, db: &DatabaseConnection) -> Result<Product> {
    let row = Rvitem::find()
        .right_join(Price)
        .left_join(Prodgroup)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrdescr")
        .column(price::Column::Barcode)
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .into_model::<ProductRow>()
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot product by barcode {} from database",
                barcode
            ))
        })?;

    Ok(row.into())
}

pub async fn find_by_id(id: i32, db: &DatabaseConnection) -> Result<Product> {
    let row = Rvitem::find()
        .right_join(Price)
        .left_join(Prodgroup)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrdescr")
        .column(price::Column::Barcode)
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(
            Condition::all()
                .add(rvitem::Column::Itemid.eq(id))
                .add(price::Column::Endtime.is_null()),
        )
        .into_model::<ProductRow>()
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot product by barcode {} from database",
                id
            ))
        })?;

    Ok(row.into())
}

pub async fn insert_product(
    product: AddProductRequest,
    user_id: i32,
    db: &DatabaseConnection,
) -> Result<Product> {
    let txn = db.begin().await?;
    let now = Utc::now().fixed_offset();

    let inserted_product = rvitem::ActiveModel {
        pgrpid: Set(product.category_id),
        descr: Set(product.name.clone()),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let inserted_price = price::ActiveModel {
        barcode: Set(product.barcode.clone()),
        count: Set(product.stock),
        buyprice: Set(product.buy_price),
        sellprice: Set(product.sell_price),
        itemid: Set(inserted_product.itemid),
        userid: Set(user_id),
        starttime: Set(Some(now)),
        endtime: Set(None),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let category_descr = prodgroup::Entity::find_by_id(product.category_id)
        .one(&txn)
        .await?
        .map(|r| r.descr)
        .unwrap_or_default();

    itemhistory::ActiveModel {
        time: Set(now),
        count: Set(Some(product.stock)),
        actionid: Set(Actions::ItemCreated.into()),
        userid: Set(user_id),
        itemid: Set(inserted_product.itemid),
        priceid1: Set(inserted_price.priceid),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    txn.commit().await?;

    Ok(Product {
        barcode: product.barcode,
        name: product.name,
        category: Category {
            id: product.category_id,
            description: category_descr,
        },
        buy_price: product.buy_price,
        sell_price: product.sell_price,
        stock: product.stock,
    })
}

pub async fn update_product(
    barcode: &str,
    product_data: UpdateProductRequest,
    user_id: i32,
    db: &DatabaseConnection,
) -> Result<Product> {
    let txn = db.begin().await?;

    let price = price::Entity::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?
        .ok_or_else(|| {
            tracing::info!("Cannot find product price");
            AppError::NotFound("Product does not exists".to_string())
        })?;

    let item = price
        .find_related(rvitem::Entity)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find product")))?;

    let mut active_item: rvitem::ActiveModel = item.into();
    if let Some(name) = product_data.name {
        active_item.descr = Set(name);
    }

    if let Some(category_id) = product_data.category_id {
        active_item.pgrpid = Set(category_id);
    }

    let _item = active_item.update(&txn).await?;

    let mut active_price: price::ActiveModel = price.into();
    if let Some(barcode) = product_data.barcode {
        active_price.barcode = Set(barcode);
    }

    if let Some(stock) = product_data.stock {
        active_price.count = Set(stock);
    }

    if let Some(buy_price) = product_data.buy_price {
        active_price.buyprice = Set(buy_price);
    }

    let _price = active_price.update(&txn).await?;

    if let Some(sell_price) = product_data.sell_price {
        /* Sell price changed, a new price row will be created. */
        let now: DateTime<FixedOffset> = Utc::now().into();

        let current = price::Entity::find()
            .filter(price::Column::Barcode.eq(barcode))
            .filter(price::Column::Endtime.is_null())
            .one(&txn)
            .await?
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find product price")))?;

        let mut closing: price::ActiveModel = current.clone().into();
        closing.endtime = Set(Some(now));
        closing.update(&txn).await?;

        let _new_price = price::ActiveModel {
            barcode: Set(current.barcode),
            itemid: Set(current.itemid),
            count: Set(current.count),
            buyprice: Set(current.buyprice),
            sellprice: Set(sell_price),
            userid: Set(user_id),
            starttime: Set(Some(now)),
            endtime: Set(None),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }

    let row = Rvitem::find()
        .right_join(Price)
        .left_join(Prodgroup)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrdescr")
        .column(price::Column::Barcode)
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .into_model::<ProductRow>()
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Cannot find product")))?;

    txn.commit().await?;

    Ok(Product::from(row))
}

pub async fn record_purchase(
    barcode: &str,
    user_id: i32,
    count: i32,
    db: &DatabaseConnection,
) -> Result<Vec<PurchaseEvent>> {
    let txn = db.begin().await?;
    let now = Utc::now();

    let price = Price::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot find price by barcode: {}",
                barcode
            ))
        })?;

    let stock_before = price.count;
    let sell_price = price.sellprice;
    let price_id = price.priceid;
    let item_id = price.itemid;

    let mut active_price: price::ActiveModel = price.into();
    active_price.count = Set(stock_before - count);
    active_price.update(&txn).await?;

    let user = Rvperson::find()
        .filter(rvperson::Column::Userid.eq(user_id))
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot find user by user_id {}",
                user_id
            ))
        })?;

    let balance_before = user.saldo;
    let mut active_user: rvperson::ActiveModel = user.into();
    active_user.saldo = Set(balance_before - count * sell_price);
    active_user.update(&txn).await?;

    let mut stock = stock_before;
    let mut balance = balance_before;
    let mut purchases = Vec::new();

    /* Storing multibuy into history as multiple individual history events. */
    for _ in 0..count {
        stock -= 1;
        balance -= sell_price;

        let saldo_history = saldohistory::ActiveModel {
            userid: Set(user_id),
            time: Set(now.into()),
            saldo: Set(Some(balance)),
            difference: Set(-sell_price),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        let item_history = itemhistory::ActiveModel {
            time: Set(now.into()),
            count: Set(Some(stock)),
            actionid: Set(Actions::BoughtBy.into()),
            itemid: Set(item_id),
            userid: Set(user_id),
            priceid1: Set(price_id),
            saldhistid: Set(Some(saldo_history.saldhistid)),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        purchases.push(PurchaseEvent {
            id: item_history.itemhistid,
            time: now,
            price: sell_price,
            balance_after: balance,
            stock_after: stock,
        });
    }

    txn.commit().await?;
    Ok(purchases)
}

pub async fn return_purchase(barcode: &str, user_id: i32, db: &DatabaseConnection) -> Result<bool> {
    let txn = db.begin().await?;
    let now = Utc::now();

    let price = Price::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?;

    let price = match price {
        None => return Ok(false),
        Some(m) => m,
    };

    let five_minutes_ago = now - chrono::Duration::minutes(5);
    let recent_purchase = Itemhistory::find()
        .inner_join(Saldohistory)
        .filter(
            Condition::all()
                .add(itemhistory::Column::Actionid.eq(i32::from(Actions::BoughtBy)))
                .add(itemhistory::Column::Userid.eq(user_id))
                .add(itemhistory::Column::Itemid.eq(price.itemid))
                .add(itemhistory::Column::Time.gt(five_minutes_ago))
                .add(
                    itemhistory::Column::Itemhistid.not_in_subquery(
                        Itemhistory::find()
                            .select_only()
                            .column(itemhistory::Column::Itemhistid2)
                            .filter(itemhistory::Column::Itemhistid2.is_not_null())
                            .into_query(),
                    ),
                ),
        )
        .order_by_desc(itemhistory::Column::Time)
        .one(&txn)
        .await?;

    let recent_purchase = match recent_purchase {
        None => return Ok(false),
        Some(r) => r,
    };

    let saldo_history = Saldohistory::find_by_id(recent_purchase.saldhistid.ok_or_else(|| {
        AppError::Internal(anyhow::format_err!(
            "Column saldhistid missing in query".to_string()
        ))
    })?)
    .one(&txn)
    .await?
    .ok_or_else(|| {
        AppError::Internal(anyhow::format_err!(format!(
            "Cannot find saldo history by id: {:?}",
            recent_purchase.saldhistid
        )))
    })?;

    let refund = -saldo_history.difference;
    let price_id = price.priceid;
    let product_id = price.itemid;
    let stock_now = price.count + 1;

    let mut active_price: price::ActiveModel = price.into();
    active_price.count = Set(stock_now);
    active_price.update(&txn).await?;

    let person = Rvperson::find()
        .filter(rvperson::Column::Userid.eq(user_id))
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot find user by id {} from database",
                user_id
            ))
        })?;

    let new_balance = person.saldo + refund;
    let mut active_person: rvperson::ActiveModel = person.into();
    active_person.saldo = Set(new_balance);
    active_person.update(&txn).await?;

    let inserted_saldohistory = saldohistory::ActiveModel {
        userid: Set(user_id),
        time: Set(now.into()),
        saldo: Set(Some(new_balance)),
        difference: Set(refund),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    itemhistory::ActiveModel {
        time: Set(now.into()),
        count: Set(Some(stock_now)),
        actionid: Set(Actions::ProductReturned.into()),
        itemid: Set(product_id),
        userid: Set(user_id),
        priceid1: Set(price_id),
        itemhistid2: Set(Some(recent_purchase.itemhistid)),
        saldhistid: Set(Some(inserted_saldohistory.saldhistid)),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    txn.commit().await?;
    Ok(true)
}

pub async fn delete_product(barcode: &str, db: &DatabaseConnection) -> Result<Product> {
    let txn = db.begin().await?;

    let product_id: i32 = Price::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .select_only()
        .column(price::Column::Itemid)
        .into_tuple()
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot product by barcode {} from database",
                barcode
            ))
        })?;

    let product = RvitemAll::find_by_id(product_id)
        .one(&txn)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot product by id {} from database",
                product_id
            ))
        })?;

    let row = Rvitem::find()
        .right_join(Price)
        .left_join(Prodgroup)
        .column(rvitem::Column::Descr)
        .column(rvitem::Column::Pgrpid)
        .column_as(prodgroup::Column::Descr, "pgrdescr")
        .column(price::Column::Barcode)
        .column(price::Column::Buyprice)
        .column(price::Column::Sellprice)
        .column(price::Column::Count)
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .into_model::<ProductRow>()
        .one(db)
        .await?
        .ok_or_else(|| {
            AppError::Internal(anyhow::format_err!(
                "Cannot product by barcode {} from database",
                barcode
            ))
        })?;

    let mut active_product: rvitem_all::ActiveModel = product.into();
    active_product.deleted = Set(true);
    active_product.update(&txn).await?;
    txn.commit().await?;

    Ok(Product::from(row))
}

pub async fn buy_in(
    barcode: &str,
    stock: i32,
    user_id: i32,
    db: &DatabaseConnection,
) -> Result<i32> {
    let txn = db.begin().await?;

    let price = price::Entity::find()
        .filter(
            Condition::all()
                .add(price::Column::Barcode.eq(barcode))
                .add(price::Column::Endtime.is_null()),
        )
        .one(&txn)
        .await?
        .ok_or_else(|| {
            tracing::info!("Cannot find product by barcode {} from database", barcode);
            AppError::NotFound("Product does not exists".to_string())
        })?;

    let new_stock = price.count + stock;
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
