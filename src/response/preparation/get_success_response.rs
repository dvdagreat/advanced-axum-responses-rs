use crate::{
    operations::operation_trait::BaseOperationTrait,
    response::{endpoint_response::EndpointResponse, success_response::SuccessResponse},
};

pub async fn get_success_response<T: BaseOperationTrait + 'static>(
    success_data: T,
) -> EndpointResponse<SuccessResponse<serde_json::Value>> {
    let (status_code, body) = success_data.get_axum_response().await;

    EndpointResponse { status_code, body }
}
