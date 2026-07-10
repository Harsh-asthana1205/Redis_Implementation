use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct Claims {
    pub family_name: Option<String>,
    pub name: Option<String>,
    pub unique_name: Option<String>,
    pub exp: Option<f64>,
    pub iat: Option<f64>,
    pub token_status: Option<String>,
}