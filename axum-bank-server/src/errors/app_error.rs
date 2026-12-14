use axum::extract::rejection::{JsonRejection,PathRejection,QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::domain::errors::DomainError;

#[derive(Debug)]
pub enum AppError{
  Domain(DomainError),

  BadRequest(StatusCode,String),

  Forbidden
}

impl IntoResponse for AppError {
  fn into_response(self) -> Response {
    let (status,msg) = match self {
      AppError::BadRequest(status,msg) => (status,msg),
      AppError::Forbidden => (StatusCode::FORBIDDEN, "cross-origin request rejected".to_string()),
      AppError::Domain(e) => match e {
        DomainError::Validation(m) => (StatusCode::BAD_REQUEST,m),
        DomainError::NotFound(what) => (StatusCode::NOT_FOUND,format!("{what} not found")),
        DomainError::Unauthorized => (StatusCode::UNAUTHORIZED,"authentication required".to_string()),
        DomainError::InvalidCredentials => (StatusCode::UNAUTHORIZED,"invalid email or password".to_string()),
        DomainError::Conflict(m) => (StatusCode::CONFLICT,m),
        DomainError::TooManyAttempts => (StatusCode::TOO_MANY_REQUESTS,"too many failed login attempts, try again later".to_string()),
        DomainError::AccountNotActive => (StatusCode::CONFLICT,"account is not active".to_string()),
        DomainError::InsufficientFunds => (StatusCode::UNPROCESSABLE_ENTITY,"insufficient funds".to_string()),
        DomainError::Infrastructure(detail) => {
          tracing::error!(error = %detail,"infrastructure error");
          (StatusCode::INTERNAL_SERVER_ERROR,"internal server error".to_string())
        }
      }
    };
    (status,Json(json!({ "error":msg }))).into_response()
  }
}

impl From<DomainError> for AppError {
  fn from(e: DomainError) -> Self {
    AppError::Domain(e)
  }
}

impl From<JsonRejection> for AppError {
  fn from(r:JsonRejection) -> Self {
    AppError::BadRequest(r.status(), r.body_text())
  }
}

impl From<PathRejection> for AppError {
  fn from(r:PathRejection) -> Self {
    AppError::BadRequest(r.status(), r.body_text())
  }
}

impl From<QueryRejection> for AppError {
  fn from(r:QueryRejection) -> Self {
    AppError::BadRequest(r.status(), r.body_text())
  }
}
