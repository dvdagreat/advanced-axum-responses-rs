use axum::extract::Query;
use serde::Deserialize;

use crate::errors::internal_server_error::InternalServerError;
use crate::operations::hello_success::HelloSuccess;

use crate::response::endpoint_response::EndpointResponse;
use crate::response::error_response::ErrorResponse;
use crate::response::preparation::get_error_response::get_error_response;
use crate::response::preparation::get_success_response::get_success_response;
use crate::response::success_response::SuccessResponse;

#[derive(Deserialize)]
pub struct QueryParams {
    pub r#type: String,
    pub msg: Option<String>,
}

pub async fn hello_handler(
    Query(params): Query<QueryParams>,
) -> Result<EndpointResponse<SuccessResponse<serde_json::Value>>, EndpointResponse<ErrorResponse>> {
    if params.r#type.as_str() == "error" {
        let error_response = InternalServerError::new(params.msg, None, None);

        return Err(get_error_response(error_response).await);
    } else {
        let result = vec!["hello".into(), "world".into()];

        Ok(get_success_response(HelloSuccess::new(result, params.msg)).await)
    }
}
