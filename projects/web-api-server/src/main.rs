use tokio::net::TcpListener;
use axum::{Router, routing::get};

async fn root() -> &'static str {
    "Web API Server is running"
}
async fn health() -> &'static str {
    "OK"
}
async fn hello() -> &'static str {
    "Hello from Axum"
}

#[tokio::main]
async fn main() {
     let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/hello", get(hello));

     let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
    
    println!("Server running on http://127.0.0.1:3000");
}
