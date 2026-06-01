use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    bus::{command_bus::CommandHandler, EventBus},
    domain::{
        commands::RegisterExternalPartyCommand,
        events::RegisteredExternalParty,
        models::ExternalParty,
    },
    persistence::ExternalPartyRepository,
};

pub struct RegisterExternalPartyHandler {
    pub event_bus: EventBus,
    pub repo: ExternalPartyRepository,
}

#[async_trait]
impl CommandHandler for RegisterExternalPartyHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: RegisterExternalPartyCommand = serde_json::from_value(payload)?;

        let ep = ExternalParty {
            uuid: Uuid::new_v4(),
            external_party_id: cmd.external_party_id.clone(),
            url: cmd.url,
            address: cmd.address,
            private_key: cmd.private_key,
        };

        self.repo.save(&ep).await?;

        let event = RegisteredExternalParty {
            event_name: "RegisteredExternalParty".to_string(),
            event_version: "1".to_string(),
            correlation_id: cmd.correlation_id,
            external_party_id: cmd.external_party_id,
        };

        self.event_bus
            .publish("RegisteredExternalParty", serde_json::to_value(&event)?)
            .await;

        Ok(())
    }
}
