use dashmap::{DashMap, DashSet};
use std::sync::Arc;
use tokio::sync::mpsc;
use crate::config::Config;

/// Global app state
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,

    /// user_id -> Vec<Sender>
    pub connections: Arc<DashMap<String, Vec<mpsc::UnboundedSender<String>>>>,

    /// chat_key -> set(user_id)
    /// chat_key = "{observable_name}:{observable_id}"
    pub subscriptions: Arc<DashMap<String, DashSet<String>>>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(config),
            connections: Arc::new(DashMap::new()),
            subscriptions: Arc::new(DashMap::new()),
        }
    }
}