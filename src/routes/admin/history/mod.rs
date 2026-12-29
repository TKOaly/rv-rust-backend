use serde::Deserialize;

pub mod deposit;
pub mod purchase;

#[derive(Deserialize)]
pub struct Pagination {
    limit: Option<u64>,
    offset: Option<i32>,
}
