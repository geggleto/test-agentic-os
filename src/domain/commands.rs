use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub trait Command: Send + Sync {
    fn command_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterExternalPartyCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub url: String,
    pub address: String,
    pub private_key: String,
}

impl Command for RegisterExternalPartyCommand {
    fn command_name(&self) -> &'static str {
        "RegisterExternalPartyCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteExternalPartyCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
}

impl Command for DeleteExternalPartyCommand {
    fn command_name(&self) -> &'static str {
        "DeleteExternalPartyCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetCreateCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub asset_id: String,
    pub asset_parent_id: String,
    pub version_id: String,
    pub representation: String,
    pub external_party_id: String,
}

impl Command for AssetCreateCommand {
    fn command_name(&self) -> &'static str {
        "AssetCreateCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAssetCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub asset_id: String,
    pub asset_parent_id: String,
    pub version_id: String,
    pub representation: String,
    pub external_party_id: String,
}

impl Command for UpdateAssetCommand {
    fn command_name(&self) -> &'static str {
        "UpdateAssetCreateCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteAssetCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub client_id: String,
    pub external_party_id: String,
}

impl Command for DeleteAssetCommand {
    fn command_name(&self) -> &'static str {
        "DeleteAssetCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitAssetCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub asset_id: String,
    pub version_id: String,
    pub representation: String,
    pub external_party_id: String,
}

impl Command for SplitAssetCommand {
    fn command_name(&self) -> &'static str {
        "SplitAssetCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShipmentCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub recipient: String,
}

impl Command for CreateShipmentCommand {
    fn command_name(&self) -> &'static str {
        "CreateShipmentCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositTokenCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
}

impl Command for DepositTokenCommand {
    fn command_name(&self) -> &'static str {
        "DepositTokenCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawTokenCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
}

impl Command for WithdrawTokenCommand {
    fn command_name(&self) -> &'static str {
        "WithdrawTokenCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptTokenCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
}

impl Command for AcceptTokenCommand {
    fn command_name(&self) -> &'static str {
        "AcceptTokenCommand"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectTokenCommand {
    pub command_name: String,
    pub correlation_id: Uuid,
    pub external_party_id: String,
    pub shipment_id: String,
    pub token_id: String,
}

impl Command for RejectTokenCommand {
    fn command_name(&self) -> &'static str {
        "RejectTokenCommand"
    }
}

/// Envelope for deserializing commands from AMQP by name
#[derive(Debug, Deserialize)]
pub struct CommandEnvelope {
    #[serde(rename = "CommandName")]
    pub command_name: String,
}
