use serde::{Deserialize, Serialize};
use specta::Type;
use thiserror::Error;
use uuid::Uuid;

use crate::infrastructure::{database::DatabaseError, observability::redact};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppErrorDto {
    pub code: String,
    pub message: String,
    pub field: Option<String>,
    pub operation_id: Option<String>,
    pub retryable: bool,
    pub diagnostic_id: Option<String>,
}

#[derive(Debug, Error)]
#[error("{code}: {safe_message}")]
pub struct AppError {
    code: &'static str,
    safe_message: &'static str,
    field: Option<String>,
    operation_id: Option<String>,
    retryable: bool,
    diagnostic_id: Option<String>,
}

impl AppError {
    #[must_use]
    pub const fn safe(code: &'static str, safe_message: &'static str, retryable: bool) -> Self {
        Self {
            code,
            safe_message,
            field: None,
            operation_id: None,
            retryable,
            diagnostic_id: None,
        }
    }

    #[must_use]
    pub fn validation(code: &'static str, safe_message: &'static str, field: &'static str) -> Self {
        Self {
            code,
            safe_message,
            field: Some(field.to_owned()),
            operation_id: None,
            retryable: false,
            diagnostic_id: None,
        }
    }

    #[must_use]
    pub fn diagnostic(
        code: &'static str,
        safe_message: &'static str,
        retryable: bool,
        internal_detail: &str,
    ) -> Self {
        let diagnostic_id = Uuid::new_v4().to_string();
        tracing::error!(
            diagnostic_id,
            code,
            detail = %redact(internal_detail),
            "application operation failed"
        );

        Self {
            code,
            safe_message,
            field: None,
            operation_id: None,
            retryable,
            diagnostic_id: Some(diagnostic_id),
        }
    }

    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }
}

impl From<AppError> for AppErrorDto {
    fn from(value: AppError) -> Self {
        Self {
            code: value.code.to_owned(),
            message: value.safe_message.to_owned(),
            field: value.field,
            operation_id: value.operation_id,
            retryable: value.retryable,
            diagnostic_id: value.diagnostic_id,
        }
    }
}

impl From<DatabaseError> for AppError {
    fn from(value: DatabaseError) -> Self {
        Self::diagnostic(
            "database.unavailable",
            "Local application data could not be opened.",
            true,
            &value.to_string(),
        )
    }
}

impl From<DatabaseError> for AppErrorDto {
    fn from(value: DatabaseError) -> Self {
        AppError::from(value).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dto_never_contains_internal_detail() {
        let error = AppError::diagnostic(
            "provider.test_failed",
            "The connection test failed.",
            true,
            "authorization: Bearer sk-canary-secret at C:\\Users\\private-user",
        );
        let dto = AppErrorDto::from(error);
        let serialized = serde_json::to_string(&dto).expect("error DTO should serialize");

        assert_eq!(dto.code, "provider.test_failed");
        assert!(!serialized.contains("sk-canary-secret"));
        assert!(!serialized.contains("private-user"));
    }
}
