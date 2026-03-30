pub(crate) mod api;
pub(crate) mod error;
pub(crate) mod models;
pub(crate) mod state;

use std::{collections::HashMap, sync::Arc};

use axum::{Router, routing};
use tokio::{net::TcpListener, sync::RwLock};
use tracing_subscriber::{
    EnvFilter, fmt, layer::SubscriberExt as _, registry, util::SubscriberInitExt as _,
};

#[tokio::main]
async fn main() -> models::Result<()> {
    let state = state::State::new();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into());

    registry().with(filter).with(fmt::layer()).init();

    let app = app(state);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .map_err(models::Error::Io)?;

    Ok(())
}

fn app(state: state::State) -> Router {
    Router::new()
        .route("/{id}", routing::get(api::get_thread))
        .route("/", routing::post(api::post_thread))
        .with_state(state)
}
