use crate::ipc::dto::{CommandErrorDto, LoginErrorDto, PatternErrorDto};
use grn_application::{session::LoginFailure, update_patterns::PatternError};
use grn_domain::error::ValueError;

impl From<ValueError> for CommandErrorDto {
    fn from(_: ValueError) -> Self {
        Self::InvalidInput
    }
}

impl From<PatternError> for PatternErrorDto {
    fn from(value: PatternError) -> Self {
        Self::Rejected {
            index: value.index,
            error: value.error.into(),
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
