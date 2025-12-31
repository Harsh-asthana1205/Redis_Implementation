use axum::{
    extract::{Extension, Path},
    response::IntoResponse,
    Json,
};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::timeout;
use redis::AsyncCommands;
use crate::auth::Claims;
use crate::DevPgPool;
use crate::models::measurement_config_data::MeasurementRequest;
use crate::utils::{
    success_response, internal_server_error_response, not_found_response,
};

pub async fn health_check(
    Extension(DevPgPool(pool)): Extension<DevPgPool>,
    Extension(redis_client): Extension<Arc<redis::Client>>,
) -> impl IntoResponse {
    let db_status = match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => "Connected",
        Err(_) => "Disconnected",
    };

    let redis_status = match timeout(Duration::from_secs(1), redis_client.get_async_connection()).await {
        Ok(Ok(mut conn)) => {
            let pong: Result<String, _> = redis::cmd("PING").query_async(&mut conn).await;
            if pong.is_ok() { "Connected" } else { "Error" }
        },
        _ => "Disconnected",
    };

    Json(json!({
        "status": "active",
        "database": db_status,
        "redis": redis_status,
    }))
}

pub async fn insert_measurement(
    _claims: Claims,
    Extension(DevPgPool(pool)): Extension<DevPgPool>,
    Extension(redis_client): Extension<Arc<redis::Client>>,
    Json(payload): Json<MeasurementRequest>,
) -> impl IntoResponse {
    let insert_sql = r#"
        INSERT INTO measurement_m_ro_standard_size (
            resellerid, 
            productid, 
            productname, 
            standard_size, 
            measurement_details, 
            measurement_notes
        ) VALUES ($1, $2, $3, $4, $5, $6)
    "#;

    match sqlx::query(insert_sql)
        .bind(&payload.resellerid)
        .bind(payload.productid)
        .bind(&payload.productname)
        .bind(&payload.standard_size)
        .bind(&payload.measurement_details)
        .bind(&payload.measurement_notes)
        .execute(&pool)
        .await 
    {
        Ok(_) => {
            if let Ok(Ok(mut conn)) = timeout(Duration::from_millis(500), redis_client.get_async_connection()).await {
                let cache_key = format!("measurement:config:{}:{}", payload.resellerid.trim().to_lowercase(), payload.productid);
                let _: () = conn.del(cache_key).await.unwrap_or(());
                println!(">>> CACHE PURGED ON INSERT");
            }
            success_response("Measurement created successfully", Some(json!({})))
        },
        Err(e) => internal_server_error_response("Insert failed", Some(&e.to_string())),
    }
}

pub async fn get_measurement_config(
    _claims: Claims,
    Extension(DevPgPool(pool)): Extension<DevPgPool>,
    Extension(redis_client): Extension<Arc<redis::Client>>,
    Path((resellerid, productid)): Path<(String, i32)>,
) -> impl IntoResponse {
    let clean_reseller = resellerid.trim().to_lowercase();
    let cache_key = format!("measurement:config:{}:{}", clean_reseller, productid);

    if let Ok(Ok(mut conn)) = timeout(Duration::from_millis(500), redis_client.get_async_connection()).await {
        let cached_data: Option<String> = conn.get(&cache_key).await.unwrap_or(None);
        if let Some(cached) = cached_data {
            if let Ok(val) = serde_json::from_str::<Value>(&cached) {
                println!(">>> REDIS HIT");
                return success_response("Retrieved from cache", Some(val));
            }
        }
    }

    let sql = "SELECT * FROM measurement_m_ro_standard_size WHERE TRIM(LOWER(resellerid)) = $1 AND productid = $2";
    match sqlx::query(sql).bind(&clean_reseller).bind(productid).fetch_all(&pool).await {
        Ok(rows) => {
            if rows.is_empty() { return not_found_response("No data found", None); }
            
            use sqlx::Row;
            let res_id = rows[0].get::<String, _>("resellerid");
            let prod_id = rows[0].get::<i32, _>("productid");
            let prod_name = rows[0].get::<String, _>("productname");

            let configs: Vec<Value> = rows.into_iter().map(|r| {
                json!({
                    "standard_size": r.get::<String, _>("standard_size"),
                    "measurement_details": r.get::<Value, _>("measurement_details"),
                    "measurement_notes": r.get::<Option<String>, _>("measurement_notes")
                })
            }).collect();

            let final_data = json!({
                "resellerid": res_id,
                "productid": prod_id,
                "productname": prod_name,
                "configurations": configs
            });

            if let Ok(Ok(mut conn)) = timeout(Duration::from_millis(500), redis_client.get_async_connection()).await {
                let json_str = final_data.to_string();
                let _: () = conn.set_ex(&cache_key, json_str, 300).await.unwrap_or(());
                println!(">>> CACHE STORED (5m TTL)");
            }

            success_response("Retrieved from DB", Some(final_data))
        },
        Err(e) => internal_server_error_response("DB Error", Some(&e.to_string())),
    }
}

pub async fn get_measurement_details(
    _claims: Claims,
    Extension(DevPgPool(pool)): Extension<DevPgPool>,
    Extension(redis_client): Extension<Arc<redis::Client>>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    let cache_key = format!("measurement:id:{}", id);

    if let Ok(Ok(mut conn)) = timeout(Duration::from_millis(500), redis_client.get_async_connection()).await {
        let cached_data: Option<String> = conn.get(&cache_key).await.unwrap_or(None);
        if let Some(cached) = cached_data {
            if let Ok(val) = serde_json::from_str::<Value>(&cached) {
                println!(">>> REDIS HIT (ID)");
                return success_response("Retrieved from cache", Some(val));
            }
        }
    }

    let sql = "SELECT * FROM measurement_m_ro_standard_size WHERE id = $1";
    match sqlx::query(sql).bind(id).fetch_optional(&pool).await {
        Ok(Some(row)) => {
            use sqlx::Row;
            let data = json!({
                "id": row.get::<i32, _>("id"),
                "resellerid": row.get::<String, _>("resellerid"),
                "productid": row.get::<i32, _>("productid"),
                "productname": row.get::<String, _>("productname"),
                "standard_size": row.get::<String, _>("standard_size"),
                "measurement_details": row.get::<Value, _>("measurement_details"),
                "measurement_notes": row.get::<Option<String>, _>("measurement_notes")
            });

            if let Ok(Ok(mut conn)) = timeout(Duration::from_millis(500), redis_client.get_async_connection()).await {
                let _: () = conn.set_ex(&cache_key, data.to_string(), 300).await.unwrap_or(());
                println!(">>> CACHE STORED (ID)");
            }

            success_response("Retrieved from DB", Some(data))
        },
        Ok(None) => not_found_response("ID not found", None),
        Err(e) => internal_server_error_response("DB Error", Some(&e.to_string())),
    }
}

pub async fn update_measurement_details_by_id(
    _claims: Claims,
    Extension(DevPgPool(pool)): Extension<DevPgPool>,
    Extension(redis_client): Extension<Arc<redis::Client>>,
    Path(id): Path<i32>,
    Json(payload): Json<MeasurementRequest>,
) -> impl IntoResponse {
    let sql = r#"
        UPDATE measurement_m_ro_standard_size 
        SET resellerid = $1, productid = $2, productname = $3, standard_size = $4, 
            measurement_details = $5, measurement_notes = $6, updated_at = CURRENT_TIMESTAMP
        WHERE id = $7
    "#;

    match sqlx::query(sql)
        .bind(&payload.resellerid).bind(payload.productid).bind(&payload.productname)
        .bind(&payload.standard_size).bind(&payload.measurement_details).bind(&payload.measurement_notes)
        .bind(id).execute(&pool).await 
    {
        Ok(res) if res.rows_affected() > 0 => {
            if let Ok(Ok(mut conn)) = timeout(Duration::from_millis(500), redis_client.get_async_connection()).await {
                let key1 = format!("measurement:id:{}", id);
                let key2 = format!("measurement:config:{}:{}", payload.resellerid.trim().to_lowercase(), payload.productid);
                let _: () = conn.del(&[key1, key2]).await.unwrap_or(());
                println!(">>> CACHE PURGED ON UPDATE");
            }
            success_response("Updated successfully", Some(json!({})))
        },
        Ok(_) => not_found_response("ID not found", None),
        Err(e) => internal_server_error_response("Update failed", Some(&e.to_string())),
    }
}