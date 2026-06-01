#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub rabbit_dsn: String,
    pub work_queue: String,
    pub private_key: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: std::env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL required"),
            rabbit_dsn: std::env::var("RABBIT_DSN").expect("RABBIT_DSN required"),
            work_queue: std::env::var("WORK_QUEUE")
                .unwrap_or_else(|_| "work_queue".into()),
            private_key: std::env::var("PRIVATE_KEY").expect("PRIVATE_KEY required"),
        }
    }
}
