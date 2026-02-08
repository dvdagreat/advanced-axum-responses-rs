use axum::http::StatusCode;

use crate::response::error_response::ErrorResponse;
// use serde::Serialize;

pub trait ErrorTrait {
    fn get_axum_response(
        &self,
    ) -> impl std::future::Future<Output = (StatusCode, ErrorResponse)> + Send;
}
