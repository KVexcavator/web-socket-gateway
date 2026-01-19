mod common;
use common::test_config;
use dashmap::DashSet;
use ws_gateway::{
    routes::ws::{
        WsCommand, cleanup_user, handle_command, observable_key
    }, 
    state::AppState,
};


#[test]
fn test_observable_key() {
    let key = observable_key("author_stream_chat", "123");
    assert_eq!(key, "author_stream_chat:123");
}

#[test]
fn test_subscribe_adds_user() {
    let state = AppState::new(test_config());
    let user_id = "user-1";

    let cmd = WsCommand::Subscribe {
        observable_name: "author_stream_chat".into(),
        observable_id: "123".into(),
    };

    handle_command(cmd, user_id, &state);

    let key = "author_stream_chat:123";
    let set = state.subscriptions.get(key).unwrap();

    assert!(set.contains(user_id));
}

#[test]
fn test_unsubscribe_removes_user() {
    let state = AppState::new(test_config());
    let user_id = "user-1";
    let key = "author_stream_chat:123";

    state
        .subscriptions
        .entry(key.into())
        .or_insert_with(DashSet::new)
        .insert(user_id.into());

    let cmd = WsCommand::Unsubscribe {
        observable_name: "author_stream_chat".into(),
        observable_id: "123".into(),
    };

    handle_command(cmd, user_id, &state);

    assert!(state.subscriptions.get(key).is_none());
}

#[test]
fn test_cleanup_user_removes_all_subscriptions() {
    let state = AppState::new(test_config());
    let user_id = "user-1";

    state.subscriptions.entry("a:1".into())
        .or_insert_with(DashSet::new)
        .insert(user_id.into());

    state.subscriptions.entry("b:2".into())
        .or_insert_with(DashSet::new)
        .insert(user_id.into());

    cleanup_user(user_id, &state);

    assert!(state.subscriptions.is_empty());
}

