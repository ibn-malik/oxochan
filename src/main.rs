pub(crate) mod api;
pub(crate) mod config;
pub(crate) mod db;
pub(crate) mod error;
pub(crate) mod models;
pub(crate) mod state;

use axum::{Router, routing};
use tokio::net::TcpListener;
use tracing_subscriber::{
    EnvFilter, fmt, layer::SubscriberExt as _, registry, util::SubscriberInitExt as _,
};

#[tokio::main]
async fn main() -> error::Result<()> {
    let config = config::Config::load()?;

    let res = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect_with(config.database.cx_opts)
        .await;
    let _pool = res.map_err(error::Error::Startup)?;

    let config = config::Config::load()?;

    let state = state::State::new();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into());

    registry().with(filter).with(fmt::layer()).init();

    let app = app(state);

    let listener = TcpListener::bind(config.server.addr()).await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.map_err(error::Error::Io)?;

    Ok(())
}

fn app(state: state::State) -> Router {
    Router::new()
        .route("/{id}", routing::get(api::get_thread))
        .route("/", routing::post(api::post_thread))
        .with_state(state)
}
