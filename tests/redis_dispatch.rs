mod common;
use common::test_config;
use dashmap::DashSet;
use ws_gateway::{redis_listener::redis_listener, state::AppState, };


#[ignore = " needed Redis(maybe later with CI"]
#[tokio::test]
async fn test_redis_event_dispatched_to_user() {
    let state = AppState::new(test_config());

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let user_id = "user-1".to_string();

    state.connections.insert(user_id.clone(), vec![tx]);
    state.subscriptions
        .entry("author_stream_chat:123".into())
        .or_insert_with(DashSet::new)
        .insert(user_id.clone());

    tokio::spawn(redis_listener(state.clone()));

    let client = redis::Client::open("redis://redis:6379").unwrap();
    #[allow(deprecated)]
    let mut con = client.get_async_connection().await.unwrap();

    redis::cmd("PUBLISH")
        .arg("updates")
        .arg(r#"{"observable_name":"author_stream_chat","observable_id":"123"}"#)
        .query_async::<_, ()>(&mut con)
        .await
        .unwrap();

    let msg = rx.recv().await.unwrap();
    assert!(msg.contains("author_stream_chat"));
}
