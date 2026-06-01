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

/// Newtype carrying the looked-up ExternalParty's private key so downstream
/// handlers can retrieve it via `Extension<ExternalPartyPrivateKey>`.
#[derive(Clone)]
pub struct ExternalPartyPrivateKey(pub String);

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

pub async fn encrypted_with_external_party(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    // 1. Require external_party_id header.
    let external_party_id = match request
        .headers()
        .get("external_party_id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
    {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"message": "external_party_id header is missing"})),
            )
                .into_response();
        }
    };

    // 2. Look up the ExternalParty.
    let ep = match state
        .ext_party_repo
        .find_by_external_party_id(&external_party_id)
        .await
    {
        Ok(party) => party,
        Err(_) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"message": "Authorization header is invalid"})),
            )
                .into_response();
        }
    };

    // 3. Require Authorization header.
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

    // 4. Consume and buffer the body.
    let (mut parts, body) = request.into_parts();

    let bytes = match axum::body::to_bytes(body, 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    // 5. Verify the signature against the ExternalParty's stored private key.
    if !verify_signature(&ep.private_key, &bytes, &auth_header) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"message": "Authorization header is invalid"})),
        )
            .into_response();
    }

    // 6. Stash the private key as a request extension for downstream handlers,
    //    then reconstruct the request with the original body bytes.
    parts
        .extensions
        .insert(ExternalPartyPrivateKey(ep.private_key.clone()));

    let reconstructed = Request::from_parts(parts, Body::from(bytes));
    next.run(reconstructed).await
}
