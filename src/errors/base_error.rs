use axum::http::StatusCode;

use crate::{errors::error_trait::ErrorTrait, response::error_response::ErrorResponse};

pub struct BaseError {
    pub message: String,
    pub status_code: u16,
}

impl BaseError {
    pub fn new(message: Option<String>, status_code: Option<u16>) -> Self {
        BaseError {
            message: message.unwrap_or("An error occurred".into()),
            status_code: status_code.unwrap_or(500),
        }
    }
}

impl ErrorTrait for BaseError {
    async fn get_axum_response(&self) -> (StatusCode, ErrorResponse) {
        (
            StatusCode::from_u16(self.status_code).unwrap(),
            ErrorResponse {
                message: self.message.clone(),
            },
        )
    }
}
