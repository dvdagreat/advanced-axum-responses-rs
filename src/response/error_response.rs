#[derive(Debug, serde::Serialize)]
pub struct ErrorResponse {
    pub message: String,
}
