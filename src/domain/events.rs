use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub trait DomainEvent: Send + Sync {
    fn event_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredExternalParty {
    pub event_name: String,
    pub event_version: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
}

impl DomainEvent for RegisteredExternalParty {
    fn event_name(&self) -> &'static str {
        "RegisteredExternalParty"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletedExternalParty {
    pub event_name: String,
    pub event_version: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
}

impl DomainEvent for DeletedExternalParty {
    fn event_name(&self) -> &'static str {
        "DeletedExternalParty"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetWasCreated {
    pub correlation_id: Uuid,
    pub asset_id: String,
    pub asset_parent_id: String,
    pub version_id: String,
    pub representation: String,
    pub external_party_id: String,
}

impl DomainEvent for AssetWasCreated {
    fn event_name(&self) -> &'static str {
        "AssetWasCreated"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetWasUpdated {
    pub correlation_id: Uuid,
    pub asset_id: String,
    pub version_id: String,
    pub representation: String,
}

impl DomainEvent for AssetWasUpdated {
    fn event_name(&self) -> &'static str {
        "AssetWasUpdated"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetWasDeleted {
    pub correlation_id: Uuid,
    pub client_id: String,
    pub external_party_id: String,
    pub event_name: String,
    pub event_version: String,
}

impl DomainEvent for AssetWasDeleted {
    fn event_name(&self) -> &'static str {
        "AssetWasDeleted"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetWasSplit {
    pub correlation_id: Uuid,
    pub asset_id: String,
    pub version_id: String,
    pub representation: String,
}

impl DomainEvent for AssetWasSplit {
    fn event_name(&self) -> &'static str {
        "AssetWasSplit"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedShipment {
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub event_name: String,
    pub event_version: String,
}

impl DomainEvent for CreatedShipment {
    fn event_name(&self) -> &'static str {
        "CreatedShipment"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositedToken {
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
    pub event_name: String,
    pub event_version: String,
}

impl DomainEvent for DepositedToken {
    fn event_name(&self) -> &'static str {
        "DepositedToken"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenWasWithdrawn {
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
    pub event_name: String,
    pub event_version: String,
}

impl DomainEvent for TokenWasWithdrawn {
    fn event_name(&self) -> &'static str {
        "TokenWasWithdrawn"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenWasAccepted {
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
    pub event_name: String,
    pub event_version: String,
}

impl DomainEvent for TokenWasAccepted {
    fn event_name(&self) -> &'static str {
        "TokenWasAccepted"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenRejected {
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
    pub event_name: String,
    pub event_version: String,
}

impl DomainEvent for TokenRejected {
    fn event_name(&self) -> &'static str {
        "TokenRejected"
    }
}
