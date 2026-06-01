use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ExternalParty {
    pub uuid: Uuid,
    pub external_party_id: String,
    pub url: String,
    pub address: String,
    pub private_key: String,
}
