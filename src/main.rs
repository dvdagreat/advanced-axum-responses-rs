use axum::{Router, routing::get};

use crate::handlers::hello::hello_handler;

pub mod errors;
pub mod handlers;
pub mod operations;
pub mod response;

#[tokio::main]
async fn main() {
    let app: Router = Router::new().route("/hello", get(hello_handler));
    // .layer(from_fn(error_boundary));

    // tcp listener and server setup
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
