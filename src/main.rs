use std::net::SocketAddr;
use ws_gateway::{
    app,
    config::Config,
    state::AppState,
    redis_listener::redis_listener,
};


#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok(); // env для dev, в prod не мешает    
    tracing_subscriber::fmt::init();

    let config = Config::from_env();    
    let state = AppState::new(config);

    tokio::spawn(redis_listener(state.clone()));
    
    let app = app::build_app(state);

    let addr: SocketAddr = "0.0.0.0:9030".parse().unwrap();

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind");

    println!("ws-gateway listening on {}", addr);

    axum::serve(listener, app).await.unwrap();
}