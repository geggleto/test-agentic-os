use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    domain::commands::{DeleteExternalPartyCommand, RegisterExternalPartyCommand},
    error::AppError,
    state::AppState,
};

fn extract_correlation_id(headers: &HeaderMap) -> Uuid {
    headers
        .get("x-correlation-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(Uuid::new_v4)
}

#[derive(Serialize)]
pub(crate) struct CommandResponse {
    correlation_id: Uuid,
}

#[derive(serde::Deserialize)]
pub(crate) struct CreateExternalPartyBody {
    external_party_id: String,
    url: String,
    address: String,
    private_key: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct DeleteExternalPartyBody {
    external_party_id: String,
}

// The body and response types are axum extractor implementation details, not
// public API surface; callers reference only the handler fn pointer.
#[allow(private_interfaces)]
pub async fn create_external_party(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateExternalPartyBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = RegisterExternalPartyCommand {
        command_name: "RegisterExternalPartyCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
        url: body.url,
        address: body.address,
        private_key: body.private_key,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state.amqp_producer.publish(&bytes).await.map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

#[allow(private_interfaces)]
pub async fn delete_external_party(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DeleteExternalPartyBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = DeleteExternalPartyCommand {
        command_name: "DeleteExternalPartyCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state.amqp_producer.publish(&bytes).await.map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}
