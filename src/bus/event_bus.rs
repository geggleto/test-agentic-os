use std::{collections::HashMap, sync::Arc};

use tokio::sync::Mutex;

pub trait EventHandler: Send + Sync {
    fn handle(&self, event_name: &str, payload: &serde_json::Value);
}

#[derive(Clone)]
pub struct EventBus {
    handlers: Arc<Mutex<HashMap<String, Vec<Arc<dyn EventHandler>>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn register(&self, event_name: &str, handler: Arc<dyn EventHandler>) {
        let mut h = self.handlers.lock().await;
        h.entry(event_name.to_string()).or_default().push(handler);
    }

    pub async fn publish(&self, event_name: &str, payload: serde_json::Value) {
        let handlers = self.handlers.lock().await;
        if let Some(hs) = handlers.get(event_name) {
            for h in hs {
                h.handle(event_name, &payload);
            }
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
