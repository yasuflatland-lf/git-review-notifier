#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    #[error("invalid app version")]
    InvalidAppVersion,
    #[error("actor line requires an actor")]
    EmptyActorLine,
    #[error("a reply requires at least one unanswered comment")]
    NoUnansweredComments,
    #[error("empty host")]
    EmptyHost,
    #[error("unsupported GitHub host")]
    UnsupportedHost,
    #[error("empty login")]
    EmptyLogin,
    #[error("empty repository owner")]
    EmptyOwner,
    #[error("empty repository name")]
    EmptyRepositoryName,
    #[error("pull request number must be positive")]
    ZeroPullRequestNumber,
    #[error("duplicate bot login")]
    DuplicateBot,
    #[error("review follow-up cannot be counted")]
    CountedReviewFollowUp,
    #[error("team request cannot be counted")]
    CountedTeamRequest,
    #[error("muted repository cannot be counted")]
    CountedMutedRepository,
    #[error("duplicate muted repository")]
    DuplicateRepository,
    #[error("blocked requires a blocker")]
    EmptyBlockers,
    #[error("waiting requires a reason")]
    EmptyWaitReasons,
    #[error("expected at least one failed check")]
    EmptyFailedChecks,
    #[error("empty check name")]
    EmptyCheckName,
    #[error("empty group key")]
    EmptyGroupKey,
    #[error("sequence position must be positive")]
    ZeroPosition,
    #[error("sequence position exceeds length")]
    PositionPastLength,
    #[error("group requires at least two pull requests")]
    GroupTooSmall,
    #[error("invalid URL")]
    InvalidUrl,
    #[error("expected HTTPS")]
    InsecureScheme,
    #[error("unexpected URL host")]
    HostMismatch,
    #[error("unexpected URL credentials")]
    UrlCredentials,
    #[error("unexpected URL port")]
    UnexpectedPort,
    #[error("absence summary requires an event")]
    EmptyAbsenceSummary,
    #[error("duplicate pull request reference")]
    DuplicatePullRequest,
    #[error("snapshot viewer does not match account")]
    ViewerMismatch,
    #[error("no shipped locales")]
    EmptyShippedLocales,
    #[error("missing en locale")]
    MissingEnglish,
    #[error("empty locale tag")]
    EmptyLocaleTag,
    #[error("locale tag listed twice")]
    DuplicateLocaleTag,
    #[error("locale is not shipped")]
    UnshippedLocale,
    #[error("shortcut requires a modifier")]
    MissingModifier,
    #[error("shortcut requires a key")]
    MissingKey,
    #[error("duplicate collapse key")]
    DuplicateCollapseKey,
    #[error("invalid UTF-8 byte range")]
    InvalidTextRange,
    #[error("empty text range")]
    EmptyTextRange,
    #[error("text ranges must be ordered and separated")]
    UnorderedTextRanges,
}
