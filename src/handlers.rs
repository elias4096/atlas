use axum::{
    body::Bytes,
    extract::Path,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use tokio::fs;
use uuid::Uuid;

// Todo:
// * Unit tests
// * Remove any use of unwrap
// * Improve response returns
// * Implement auth

pub async fn create_image(headers: HeaderMap, body: Bytes) -> Response {
    // Get content-type header if exists with valid ASCII value.
    let Some(content_type) = headers.get("content-type").and_then(|x| x.to_str().ok()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    // For simplicity, enforce PNG-only.
    if content_type != "image/png" {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }

    // Generate uniqe id.
    let id = Uuid::new_v4();

    // Todo: Does not work in container.
    // Create 'storage' folder if not exists.
    if fs::create_dir_all("storage").await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let path = format!("storage/{}.png", id);

    // Write image to disk.
    if fs::write(path, &body).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    (StatusCode::CREATED, id.to_string()).into_response()
}

pub async fn read_image(Path(id): Path<Uuid>) -> Response {
    let path = format!("storage/{}.png", id);

    // Read image bytes from disk.
    let Ok(bytes) = fs::read(&path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "image/png".parse().unwrap());

    (StatusCode::OK, headers, Bytes::from(bytes)).into_response()
}

pub async fn delete_image(Path(id): Path<Uuid>) -> Response {
    let path = format!("storage/{}.png", id);

    // Does the image file exist?
    if fs::metadata(&path).await.is_err() {
        return StatusCode::NOT_FOUND.into_response();
    }

    // Remove image file.
    if fs::remove_file(&path).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    StatusCode::NO_CONTENT.into_response()
}
