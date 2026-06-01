// The body and response types are axum extractor/responder implementation details,
// not public API surface — callers reference only the handler function pointers.
#![allow(private_interfaces)]

use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    domain::commands::{AssetCreateCommand, DeleteAssetCommand, SplitAssetCommand, UpdateAssetCommand},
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
pub(crate) struct CreateAssetBody {
    asset_id: String,
    asset_parent_id: String,
    version_id: String,
    representation: String,
    external_party_id: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct UpdateAssetBody {
    asset_id: String,
    asset_parent_id: String,
    version_id: String,
    representation: String,
    external_party_id: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct DeleteAssetBody {
    asset_id: String,
    external_party_id: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct SplitAssetBody {
    asset_id: String,
    version_id: String,
    representation: String,
    external_party_id: String,
}

pub async fn create_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateAssetBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = AssetCreateCommand {
        command_name: "AssetCreateCommand".into(),
        correlation_id,
        asset_id: body.asset_id,
        asset_parent_id: body.asset_parent_id,
        version_id: body.version_id,
        representation: body.representation,
        external_party_id: body.external_party_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state.amqp_producer.publish(&bytes).await.map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

pub async fn update_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdateAssetBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = UpdateAssetCommand {
        command_name: "UpdateAssetCreateCommand".into(),
        correlation_id,
        asset_id: body.asset_id,
        asset_parent_id: body.asset_parent_id,
        version_id: body.version_id,
        representation: body.representation,
        external_party_id: body.external_party_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state.amqp_producer.publish(&bytes).await.map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

pub async fn delete_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DeleteAssetBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = DeleteAssetCommand {
        command_name: "DeleteAssetCommand".into(),
        correlation_id,
        client_id: body.asset_id,
        external_party_id: body.external_party_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state.amqp_producer.publish(&bytes).await.map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}

pub async fn split_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SplitAssetBody>,
) -> Result<Json<CommandResponse>, AppError> {
    let correlation_id = extract_correlation_id(&headers);

    let cmd = SplitAssetCommand {
        command_name: "SplitAssetCommand".into(),
        correlation_id,
        asset_id: body.asset_id,
        version_id: body.version_id,
        representation: body.representation,
        external_party_id: body.external_party_id,
    };

    let bytes = serde_json::to_vec(&cmd).map_err(|e| AppError::Internal(e.into()))?;
    state.amqp_producer.publish(&bytes).await.map_err(AppError::Internal)?;

    Ok(Json(CommandResponse { correlation_id }))
}
