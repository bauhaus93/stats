use axum::{routing::get, Router};
use log::{error, info, warn};

#[tokio::main]
async fn main() {
    let host: &str = "0.0.0.0:3000";

    env_logger::init();

    let app = Router::new().route("/", get(|| async { "Hello Wolrd" }));

    let listener = match tokio::net::TcpListener::bind(host).await {
        Ok(l) => {
            info!("Listening on {host}");
            l
        }
        Err(e) => {
            error!("Could not listen on {host}: {e}");
            return;
        }
    };
    match axum::serve(listener, app).await {
        Err(e) => error!("Axum Server: {e}"),
        _ => {
            return;
        }
    };
}
