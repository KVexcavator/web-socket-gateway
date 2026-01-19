use futures_util::StreamExt;
use serde::Deserialize;
use tracing::*;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
struct RedisEvent {
    observable_name: String,
    observable_id: String,
}

pub async fn redis_listener(state: AppState) {
    let client = redis::Client::open("redis://redis:6379")
        .expect("redis client");

    let mut pubsub = client
        .get_async_pubsub()
        .await
        .expect("redis pubsub");

    pubsub.subscribe("updates").await.unwrap();

    info!("redis listener started");

    let mut stream = pubsub.on_message();

    while let Some(msg) = stream.next().await {
        let payload: String = match msg.get_payload() {
            Ok(v) => v,
            Err(e) => {
                warn!("bad redis payload: {:?}", e);
                continue;
            }
        };

        let event: RedisEvent = match serde_json::from_str(&payload) {
            Ok(v) => v,
            Err(e) => {
                warn!("bad redis payload: {:?} {:?}", payload, e);
                continue;
            }
        };

        let key = format!("{}:{}", event.observable_name, event.observable_id);

        if let Some(users) = state.subscriptions.get(&key) {
            for user_id in users.iter() {
                if let Some(conns) = state.connections.get(user_id.key()) {
                    for tx in conns.iter() {
                        let _ = tx.send(payload.clone());
                    }
                }
            }
        }
    }
}
