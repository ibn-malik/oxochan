use axum::{Form, extract, response};

use crate::{error, models, state};

pub(crate) async fn get_thread(
    extract::State(state): extract::State<state::State>,
    extract::Path(id): extract::Path<u32>,
) -> Result<response::Json<models::Thread>, error::AppError> {
    let db = state.db.read().await;

    tracing::info!(%id, "Fetching thread");

    let thread = db.get(&id).cloned().ok_or(error::AppError::NotFound)?;

    Ok(response::Json(thread))
}

pub(crate) async fn post_thread(
    extract::State(state): extract::State<state::State>,
    Form(thread): Form<models::Thread>,
) -> response::Json<models::Thread> {
    let mut db = state.db.write().await;

    tracing::info!(?thread, "Creating thread");

    db.insert(thread.id, thread.clone());

    response::Json(thread)
}
