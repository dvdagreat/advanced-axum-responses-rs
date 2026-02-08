use crate::{
    errors::error_trait::ErrorTrait,
    response::{endpoint_response::EndpointResponse, error_response::ErrorResponse},
};

pub async fn get_error_response<T: ErrorTrait>(error: T) -> EndpointResponse<ErrorResponse> {
    let (status_code, body) = error.get_axum_response().await;

    EndpointResponse { status_code, body }
}
