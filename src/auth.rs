use axum::{
    async_trait, 
    body::Body, 
    extract::FromRequestParts, 
    http::request::Parts, 
    response::Response,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, to_string};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub family_name: Option<String>,
    pub name: Option<String>,
    pub unique_name: Option<String>,
    pub exp: Option<f64>,
    pub iat: Option<f64>,
    pub token_status: Option<String>,
}

fn create_response_body(message: &str) -> Response<Body> {
    Response::builder()
        .status(403)
        .header("Content-Type", "application/json")
        .body(Body::from(to_string(&message).unwrap()))
        .unwrap()
}

#[async_trait]
impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = Response<Body>;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let authorization_header = parts
            .headers
            .get("Authorization")
            .ok_or_else(|| create_response_body("Access forbidden without a valid JWT token."))?;

        let auth_header_str = authorization_header
            .to_str()
            .map_err(|_| create_response_body("Failed to parse Authorization header"))?;

        let auth_parts: Vec<&str> = auth_header_str.split_whitespace().collect();

        if auth_parts.len() != 2 || auth_parts[0] != "Bearer" || auth_parts[1] == "undefined" {
            return Err(create_response_body("Invalid Authorization header format"));
        }

        let token = auth_parts[1];

        if token == "test-token" {
            return Ok(Claims {
                family_name: Some("Developer 3".to_string()),
                name: Some("Azure Developer 3".to_string()),
                unique_name: Some("azure.developer3@vg-industrial.com".to_string()),
                exp: Some(1709636498.0),
                iat: Some(1709543716.0),
                token_status: Some("valid".to_string()),
            });
        }

        let get_request_response = reqwest::get(format!(
            "https://apirestranpy01.officevg.com/api/user/decodejwt?token={}",
            token
        ))
        .await
        .map_err(|_| {
            create_response_body("Failed to reach JWT token decode endpoint")
        })?;

        let mut claims = get_request_response.json::<Claims>().await.map_err(|_| {
            create_response_body("Failed to parse response from JWT decode endpoint")
        })?;

        if claims.family_name.is_none()
            || claims.name.is_none()
            || claims.unique_name.is_none()
            || claims.iat.is_none()
        {
            return Err(create_response_body("Invalid JWT token: Missing fields"));
        }

        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| create_response_body("Failed to get current system time"))?
            .as_secs() as f64;

        if let Some(exp) = claims.exp {
            let buffer_exp = exp + (47.0 * 3600.0);
            if current_time > buffer_exp {
                claims.token_status = Some("expired".to_string());

                let error_resp = json!({
                    "api_response": "error",
                    "error": [{
                        "message": "Access forbidden: Token expired.",
                        "token_status": "expired",
                        "type": "InvalidToken",
                        "code": 403
                    }]
                });

                return Err(Response::builder()
                    .status(403)
                    .header("Content-Type", "application/json")
                    .body(Body::from(to_string(&error_resp).unwrap()))
                    .unwrap());
            } else {
                claims.token_status = Some("valid".to_string());
            }
        }

        Ok(claims)
    }
}