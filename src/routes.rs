use sqlx::PgPool;
use crate::controllers::manage_reseller::get_all_reseller_data_manage_reseller;

use axum::{
    routing::get,
    Router,
};

pub fn routes() -> Router {
    Router::new()
    .nest("/config", manage_reseller_routes())
}

fn manage_reseller_routes() -> Router {
    Router::new()
        .route("/vgmaster/manage/resellerlist",get(get_all_reseller_data_manage_reseller))
}