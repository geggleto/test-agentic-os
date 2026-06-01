// The body and response types are axum extractor/responder implementation details,
// not public API surface — callers reference only the handler function pointers.
#![allow(private_interfaces)]

use axum::{http::HeaderMap, Json};
use uuid::Uuid;

use crate::{
    domain::commands::{
        AcceptTokenCommand, CreateShipmentCommand, DepositTokenCommand, RejectTokenCommand,
        WithdrawTokenCommand,
    },
    error::AppError,
};

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

fn extract_correlation_id(headers: &HeaderMap) -> Uuid {
    headers
        .get("x-correlation-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(Uuid::new_v4)
}

#[derive(serde::Serialize)]
pub(crate) struct CommandResponse {
    correlation_id: Uuid,
}

// ---------------------------------------------------------------------------
// Request body types
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize)]
pub struct CreateShipmentBody {
    pub shipment_id: String,
    pub recipient: String,
    pub external_party_id: String,
}

#[derive(serde::Deserialize)]
pub struct TokenBody {
    pub shipment_id: String,
    pub token_id: String,
    pub external_party_id: String,
}

// ---------------------------------------------------------------------------
// Route handlers
// ---------------------------------------------------------------------------

/// `POST /shipment`
pub async fn create_shipment(
    axum::extract::State(state): axum::extract::State<crate::state::AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateShipmentBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = CreateShipmentCommand {
        command_name: "CreateShipmentCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
        shipment_id: body.shipment_id,
        recipient: body.recipient,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state
        .amqp_producer
        .publish(&bytes)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

/// `POST /shipment/deposit`
pub async fn deposit_token(
    axum::extract::State(state): axum::extract::State<crate::state::AppState>,
    headers: HeaderMap,
    Json(body): Json<TokenBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = DepositTokenCommand {
        command_name: "DepositTokenCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
        shipment_id: body.shipment_id,
        token_id: body.token_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state
        .amqp_producer
        .publish(&bytes)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

/// `POST /shipment/withdraw`
pub async fn withdraw_token(
    axum::extract::State(state): axum::extract::State<crate::state::AppState>,
    headers: HeaderMap,
    Json(body): Json<TokenBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = WithdrawTokenCommand {
        command_name: "WithdrawTokenCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
        shipment_id: body.shipment_id,
        token_id: body.token_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state
        .amqp_producer
        .publish(&bytes)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

/// `POST /shipment/accept`
pub async fn accept_token(
    axum::extract::State(state): axum::extract::State<crate::state::AppState>,
    headers: HeaderMap,
    Json(body): Json<TokenBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = AcceptTokenCommand {
        command_name: "AcceptTokenCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
        shipment_id: body.shipment_id,
        token_id: body.token_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state
        .amqp_producer
        .publish(&bytes)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

/// `POST /shipment/reject`
pub async fn reject_token(
    axum::extract::State(state): axum::extract::State<crate::state::AppState>,
    headers: HeaderMap,
    Json(body): Json<TokenBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = RejectTokenCommand {
        command_name: "RejectTokenCommand".into(),
        correlation_id,
        external_party_id: body.external_party_id,
        shipment_id: body.shipment_id,
        token_id: body.token_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state
        .amqp_producer
        .publish(&bytes)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}
