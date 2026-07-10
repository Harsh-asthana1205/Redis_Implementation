use crate::models::auth_models::Claims;
use axum::{
    async_trait, body::Body, extract::FromRequestParts, http::request::Parts, response::Response,
};
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

// ONE clean helper for all auth failures
fn auth_error(msg: &str, status: &str) -> Response<Body> {
    let body = json!({
        "api_status": "error",
        "error": { "message": msg, "token_status": status, "code": 403 }
    });

    Response::builder()
        .status(403)
        .header("Content-Type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap_or_else(|_| Response::new(Body::from("Auth Error")))
}

#[async_trait]
impl<S> FromRequestParts<S> for Claims where S: Send + Sync {
    type Rejection = Response<Body>;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // 1. Get Header (Minimal & Safe)
        let auth_header = parts.headers.get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| auth_error("Missing Token", "missing"))?;

        if !auth_header.starts_with("Bearer ") {
            return Err(auth_error("Invalid Format", "invalid"));
        }
        let token = &auth_header[7..];

        // 2. Test Token Shortcut
        if token == "test-token" {
            return Ok(Claims {
                unique_name: Some("admin@example.com".to_string()),
                token_status: Some("valid".to_string()),
                ..Default::default()
            });
        }

        // 3. Remote Verify (The core logic)
        let url = format!("https://apirestranpy01.officevg.com/api/user/decodejwt?token={}", token);
        let resp = reqwest::get(url).await
            .map_err(|_| auth_error("Auth Service Down", "error"))?;

        let mut claims = resp.json::<Claims>().await
            .map_err(|_| auth_error("Invalid Token Data", "invalid"))?;

        // 4. Expiry Check (Cleaned up the math)
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as f64;
        if let Some(exp) = claims.exp {
            if now > (exp + 169200.0) { // 169200 = 47 hours grace period
                return Err(auth_error("Token Expired", "expired"));
            }
        }

        claims.token_status = Some("valid".to_string());
        Ok(claims)
    }
}