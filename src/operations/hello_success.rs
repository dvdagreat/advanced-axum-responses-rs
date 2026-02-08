use crate::{
    operations::operation_trait::BaseOperationTrait, response::success_response::SuccessResponse,
};
use axum::http::StatusCode;

pub struct HelloSuccess {
    data: Vec<String>,
    message: Option<String>,
}

impl HelloSuccess {
    pub fn new(data: Vec<String>, message: Option<String>) -> Self {
        HelloSuccess { data, message }
    }
}

impl BaseOperationTrait for HelloSuccess {
    async fn get_axum_response(&self) -> (StatusCode, SuccessResponse<serde_json::Value>) {
        let data = SuccessResponse {
            message: self
                .message
                .clone()
                .unwrap_or_else(|| "Internal Server Error".into()),
            data: serde_json::to_value(&self.data).unwrap(),
        };

        (StatusCode::from_u16(200).unwrap(), data)
    }
}
