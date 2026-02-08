use axum::{Json, http::status::StatusCode, response::IntoResponse};
use serde::Serialize;

#[derive(Debug)]
pub struct EndpointResponse<T> {
    pub status_code: StatusCode,
    pub body: T,
}

impl<T: Serialize> IntoResponse for EndpointResponse<T> {
    fn into_response(self) -> axum::response::Response {
        (self.status_code, Json(self.body)).into_response()
    }
}
