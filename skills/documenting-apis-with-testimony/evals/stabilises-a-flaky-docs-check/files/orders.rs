// src/http/handlers/orders.rs
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::Order;

pub async fn store(Json(input): Json<Value>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let reference = format!("ORD-{}", laravel::str::random(8).to_uppercase());
    let order = Order::create_from(&input, &reference).await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": order.id, "reference": reference, "total": order.total }))))
}
