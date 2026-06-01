use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use async_trait::async_trait;
use tokio::sync::Mutex;

#[async_trait]
pub trait CommandHandler: Send + Sync {
    async fn handle(&self, payload: serde_json::Value) -> Result<()>;
}

#[derive(Clone)]
pub struct CommandBus {
    handlers: Arc<Mutex<HashMap<String, Arc<dyn CommandHandler>>>>,
}

impl CommandBus {
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn register(&self, command_name: &str, handler: Arc<dyn CommandHandler>) {
        self.handlers
            .lock()
            .await
            .insert(command_name.to_string(), handler);
    }

    pub async fn dispatch(&self, command_name: &str, payload: serde_json::Value) -> Result<()> {
        let handlers = self.handlers.lock().await;
        match handlers.get(command_name) {
            Some(h) => h.handle(payload).await,
            None => Err(anyhow::anyhow!(
                "no handler for command: {}",
                command_name
            )),
        }
    }
}

impl Default for CommandBus {
    fn default() -> Self {
        Self::new()
    }
}
