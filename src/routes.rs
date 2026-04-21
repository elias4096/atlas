use axum::{
    Router,
    routing::{delete, get, post},
};

use crate::handlers;

pub fn router() -> Router {
    Router::new()
        .route("/images", post(handlers::create_image))
        .route("/images/{id}", get(handlers::read_image))
        .route("/images/{id}", delete(handlers::delete_image))
}
