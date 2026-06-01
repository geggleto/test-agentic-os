pub mod asset;
pub mod external_party;
pub mod health;
pub mod shipment;

use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

use crate::{
    middleware::{
        auth_signed_by_client::auth_signed_by_client,
        encrypted_with_external_party::encrypted_with_external_party,
    },
    routes::{asset::*, external_party::*, health::health_check, shipment::*},
    state::AppState,
};

pub fn create_router(state: AppState) -> Router {
    // Routes protected by AuthSignedByClient (client-signed requests only).
    let auth_signed_routes = Router::new()
        .route("/external_party", post(create_external_party))
        .route("/external_party", delete(delete_external_party))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_signed_by_client,
        ));

    // Routes protected by EncryptedWithExternalParty (external-party-signed requests).
    let encrypted_routes = Router::new()
        .route("/asset", post(create_asset))
        .route("/asset", put(update_asset))
        .route("/asset", delete(delete_asset))
        .route("/asset/split", post(split_asset))
        .route("/shipment", post(create_shipment))
        .route("/shipment/deposit", post(deposit_token))
        .route("/shipment/withdraw", post(withdraw_token))
        .route("/shipment/accept", post(accept_token))
        .route("/shipment/reject", post(reject_token))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            encrypted_with_external_party,
        ));

    Router::new()
        .route("/health-check", get(health_check))
        .merge(auth_signed_routes)
        .merge(encrypted_routes)
        .with_state(state)
}
