use axum::{
    extract::{Extension},
    response::{Response},
    body::Body,
};
use std::sync::Arc;
use sqlx::PgPool;
use crate::cache::redis::{cache_get, cache_set};
use crate::utils::{generate_success_response, generate_error_response};
use crate::models::reseller_models::RUser;


pub async fn get_all_reseller_data_manage_reseller(
    _claims: crate::models::auth_models::Claims,
    Extension(redis_client): Extension<Arc<redis::Client>>,
    Extension(pg_pool): Extension<PgPool>,
) -> Result<Response<Body>, Response<Body>> {
    let cache_key = "app:reseller:list:active_all";
    match cache_get::<serde_json::Value>(&redis_client, cache_key).await {
        Ok(Some(cached_val)) => {
            println!("Cache hit for resellers");
            return Ok(generate_success_response("Successfully fetched reseller data (cached)", Some(cached_val)));
        }
        Ok(None) => println!("Cache miss for resellers"),
        Err(e) => eprintln!("Redis read error: {:?}", e),
    }
    let query_result = sqlx::query_as::<_, RUser>(
        r#"
                SELECT 
                ruserid, 
                username, 
                usercountry, 
                isactive, 
                created_at::date as year_joined, 
                TO_CHAR(created_at::date, 'DD/MM/YY') AS year_joined_formatted,
                unpaid,
                resellercurrency,
                company_name
                FROM rusers_ro WHERE isactive = true AND ruserid ~ '^R-[0-9]+$'
                ORDER BY company_name ASC
                "#,
    )
    .fetch_all(&pg_pool)
    .await;

    match query_result {
        Ok(ruser) => {
            let final_data = serde_json::json!(ruser);
            let _ = cache_set(&redis_client, cache_key, &final_data, 600).await
                .map_err(|e| eprintln!("Failed to update cache: {:?}", e));
            Ok(generate_success_response("Successfully fetched reseller data",Some(ruser)))
        }
        Err(err) => {
            sentry::capture_error(&err);
            Err(generate_error_response(&format!("Error fetching reseller data: {:?}",err)))
        }
    }
}