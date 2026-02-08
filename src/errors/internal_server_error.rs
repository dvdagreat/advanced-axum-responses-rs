use axum::http::StatusCode;

use crate::{errors::error_trait::ErrorTrait, response::error_response::ErrorResponse};

pub struct ErrorMeta {
    pub something: String,
}

pub struct InternalServerError {
    pub message: String,
    pub status_code: u16,
    pub meta: Option<ErrorMeta>,
}

impl InternalServerError {
    pub fn new(message: Option<String>, status_code: Option<u16>, meta: Option<ErrorMeta>) -> Self {
        InternalServerError {
            message: message.unwrap_or("An error occurred".into()),
            status_code: status_code.unwrap_or(500),
            meta,
        }
    }
}

impl ErrorTrait for InternalServerError {
    async fn get_axum_response(&self) -> (StatusCode, ErrorResponse) {
        (
            StatusCode::from_u16(self.status_code).unwrap(),
            ErrorResponse {
                message: self.message.clone(),
            },
        )
    }
}
