use anyhow::Result;
use async_trait::async_trait;

use crate::{
    bus::{command_bus::CommandHandler, EventBus},
    domain::{
        commands::DeleteExternalPartyCommand,
        events::DeletedExternalParty,
    },
    persistence::ExternalPartyRepository,
};

pub struct DeleteExternalPartyHandler {
    pub event_bus: EventBus,
    pub repo: ExternalPartyRepository,
}

#[async_trait]
impl CommandHandler for DeleteExternalPartyHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: DeleteExternalPartyCommand = serde_json::from_value(payload)?;

        let ep = self
            .repo
            .find_by_external_party_id(&cmd.external_party_id)
            .await?;

        self.repo.remove(&ep).await?;

        let event = DeletedExternalParty {
            event_name: "DeletedExternalParty".to_string(),
            event_version: "1".to_string(),
            correlation_id: cmd.correlation_id,
            external_party_id: cmd.external_party_id,
        };

        self.event_bus
            .publish("DeletedExternalParty", serde_json::to_value(&event)?)
            .await;

        Ok(())
    }
}
