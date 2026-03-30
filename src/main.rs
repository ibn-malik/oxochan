pub(crate) mod models;

use std::{collections::HashMap, sync::Arc};

use axum::{Form, Router, extract, response, routing};
use tokio::{net::TcpListener, sync::RwLock};
use tracing_subscriber::{
    EnvFilter, fmt, layer::SubscriberExt as _, registry, util::SubscriberInitExt as _,
};

#[tokio::main]
async fn main() -> models::Result<()> {
    let db = Arc::new(RwLock::new(HashMap::new()));

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into());

    registry().with(filter).with(fmt::layer()).init();

    let app = app(db);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .map_err(models::Error::Io)?;

    Ok(())
}

fn app(db: models::Db) -> Router {
    Router::new()
        .route("/{id}", routing::get(get_thread))
        .route("/", routing::post(post_thread))
        .with_state(db)
}

#[axum::debug_handler]
async fn get_thread(
    extract::State(db): extract::State<models::Db>,
    extract::Path(id): extract::Path<u32>,
) -> Result<response::Json<models::Thread>, models::AppError> {
    let db = db.read().await;

    tracing::info!(%id);

    let thread = db.get(&id).cloned().ok_or(models::AppError::NotFound)?;

    Ok(response::Json(thread))
}

#[axum::debug_handler]
async fn post_thread(Form(thread): Form<models::Thread>) -> response::Json<models::Thread> {
    tracing::info!(?thread);

    response::Json(thread)
}
