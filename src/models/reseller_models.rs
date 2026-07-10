use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RUser {
    pub ruserid: String,
    pub username: String,
    pub usercountry: Option<String>,
    pub isactive: bool,
    pub year_joined: chrono::NaiveDate,
    pub year_joined_formatted: String,
    pub unpaid: bool,
    pub resellercurrency: Option<String>,
    pub company_name: Option<String>,
}