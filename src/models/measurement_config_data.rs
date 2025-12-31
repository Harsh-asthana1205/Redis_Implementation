use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize)]
pub struct ApiError {
    pub status: String,
    pub message: String,
}


#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)] 
pub struct MeasurementRequest {
    pub id: Option<i32>,
    pub resellerid: String,
    pub productid: i32,
    pub productname: String,
    pub standard_size: String,
    #[sqlx(json)]
    pub measurement_details: serde_json::Value, 
    pub measurement_notes: Option<String>,
}