use crate::ipc::dto::{CommandErrorDto, LoginErrorDto, PatternErrorDto};
use pr_nudger_application::{session::LoginFailure, update_patterns::SavePatternsError};
use pr_nudger_domain::error::ValueError;

impl From<ValueError> for CommandErrorDto {
    fn from(_: ValueError) -> Self {
        Self::InvalidInput
    }
}

impl From<SavePatternsError> for PatternErrorDto {
    fn from(value: SavePatternsError) -> Self {
        match value {
            SavePatternsError::Rejected(error) => Self::Rejected {
                index: error.index,
                error: error.error.into(),
            },
            SavePatternsError::NotSaved(_) => Self::NotSaved,
        }
    }
}

impl From<LoginFailure> for LoginErrorDto {
    fn from(value: LoginFailure) -> Self {
        Self::Failed {
            failure: (&value).into(),
        }
    }
}
