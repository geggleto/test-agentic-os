pub trait QueueNameStrategy: Send + Sync {
    fn queue_name(&self, command_name: &str) -> String;
}

pub struct SingleQueueStrategy {
    queue_name: String,
}

impl SingleQueueStrategy {
    pub fn new(queue_name: impl Into<String>) -> Self {
        Self {
            queue_name: queue_name.into(),
        }
    }
}

impl QueueNameStrategy for SingleQueueStrategy {
    fn queue_name(&self, _command_name: &str) -> String {
        self.queue_name.clone()
    }
}

pub struct CommandDrivenQueueStrategy;

impl QueueNameStrategy for CommandDrivenQueueStrategy {
    fn queue_name(&self, command_name: &str) -> String {
        command_name.to_string()
    }
}
