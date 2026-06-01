use axum::{
    body::Body,
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use k256::ecdsa::{signature::Verifier, Signature, SigningKey, VerifyingKey};
use serde_json::json;

use crate::state::AppState;

fn verify_signature(private_key_hex: &str, body_bytes: &[u8], sig_hex: &str) -> bool {
    let Ok(key_bytes) = hex::decode(private_key_hex) else {
        return false;
    };
    let Ok(signing_key) = SigningKey::from_slice(&key_bytes) else {
        return false;
    };
    let verifying_key = VerifyingKey::from(&signing_key);
    let Ok(sig_bytes) = hex::decode(sig_hex) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&sig_bytes) else {
        return false;
    };
    verifying_key.verify(body_bytes, &signature).is_ok()
}

pub async fn auth_signed_by_client(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let auth_header = match request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
    {
        Some(h) => h,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"message": "Authorization header is missing"})),
            )
                .into_response();
        }
    };

    let (parts, body) = request.into_parts();

    let bytes = match axum::body::to_bytes(body, 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if !verify_signature(&state.config.private_key, &bytes, &auth_header) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"message": "Authorization header is invalid"})),
        )
            .into_response();
    }

    let reconstructed = Request::from_parts(parts, Body::from(bytes));
    next.run(reconstructed).await
}
