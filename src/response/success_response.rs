#[derive(Debug, serde::Serialize)]
pub struct SuccessResponse<T> {
    pub data: T,
    pub message: String,
}
