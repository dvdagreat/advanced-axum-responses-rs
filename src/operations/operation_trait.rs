use axum::http::StatusCode;
// use serde::Serialize;

use crate::response::success_response::SuccessResponse;

pub trait BaseOperationTrait {
    fn get_axum_response(
        &self,
    ) -> impl std::future::Future<Output = (StatusCode, SuccessResponse<serde_json::Value>)> + Send;
}
