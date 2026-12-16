use axum::{Router, response::Redirect, routing::get};
use std::{env, net::SocketAddr};
use tower_http::{services::ServeDir, trace::TraceLayer};

#[tokio::main]
async fn main() {
    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let app = Router::new()
        .route("/", get(|| async { Redirect::permanent("/easyel/") }))
        .nest_service(
            "/easyel",
            ServeDir::new("public").append_index_html_on_directories(true),
        )
        .layer(TraceLayer::new_for_http());
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    println!("EasyEL kör på http://{address}/easyel/");
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
