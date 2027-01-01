use crate::{
    activity::ActivityError, appearance::AppearanceError, attention::AttentionError,
    display::DisplayError, fading::FadingError, grouping::GroupingError, identity::IdentityError,
    language::LanguageError, marked_text::MarkedTextError, merge_readiness::MergeReadinessError,
    open_target::OpenTargetError, pull_request::PullRequestError, settings::SettingsError,
    tracking::TrackingError, update::UpdateError,
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    #[error(transparent)]
    Identity(#[from] IdentityError),
    #[error(transparent)]
    Attention(#[from] AttentionError),
    #[error(transparent)]
    MergeReadiness(#[from] MergeReadinessError),
    #[error(transparent)]
    PullRequest(#[from] PullRequestError),
    #[error(transparent)]
    Grouping(#[from] GroupingError),
    #[error(transparent)]
    Display(#[from] DisplayError),
    #[error(transparent)]
    OpenTarget(#[from] OpenTargetError),
    #[error(transparent)]
    Activity(#[from] ActivityError),
    #[error(transparent)]
    Tracking(#[from] TrackingError),
    #[error(transparent)]
    Language(#[from] LanguageError),
    #[error(transparent)]
    Appearance(#[from] AppearanceError),
    #[error(transparent)]
    Fading(#[from] FadingError),
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    MarkedText(#[from] MarkedTextError),
    #[error(transparent)]
    Update(#[from] UpdateError),
}
