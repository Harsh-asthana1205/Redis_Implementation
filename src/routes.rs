use sqlx::PgPool;
use crate::controllers::manage_measurement::{insert_measurement, get_measurement_config, get_measurement_details, update_measurement_details_by_id};

use axum::{
    routing::{delete, get, post, put},
    Router,
};

pub fn routes() -> Router {
    Router::new()
    .nest("/measurement", measurement_routes())
}

fn measurement_routes() -> Router {
    Router::new()
        .route("/config/add_products", post(insert_measurement))
        .route("/config/fetch_all/:resellerid/:productid", get(get_measurement_config))
        .route("/:id", get(get_measurement_details))
        .route("/update/:id", put(update_measurement_details_by_id))
}