// src/http/handlers/password_resets.rs
use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn store(Json(input): Json<Value>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let token = laravel::str::random(64);
    crate::models::PasswordReset::issue(input["email"].as_str().unwrap_or_default(), &token).await?;
    Ok((StatusCode::CREATED, Json(json!({ "reset_link": format!("https://shop.test/reset/{token}") }))))
}
