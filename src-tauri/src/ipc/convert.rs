use super::dto::*;
use grn_application::{
    errors::ShortcutError,
    list_repositories::RepositoryEntry,
    preview_pattern::{PatternPreviewState, PreviewOutcome},
    session::{LoginFailure, LoginState, SyncFailure, SyncPhase, SyncStatus},
    update_patterns::PatternError,
    view_state::{PanelAccess, PanelState, SettingsState},
};
use grn_domain::{
    attention::AttentionCategory,
    display::{
        ActorActivity, ActorLine, DisplayTree, Emphasis, Entry, Group, PreviewRows, Row, Section,
        StatusLine,
    },
    error::ValueError,
    grouping::{GroupKey, PatternKind, PatternRule, Sequence, Slot, TemplateError},
    identity::{Account, Actor, PullRequestRef, RepositoryName},
    language::{LanguagePreference, Locale, ShippedLocales},
    marked_text::MarkedText,
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    pull_request::ReviewRequestTarget,
    section::SectionKey,
    settings::{AccessScope, CollapseKey, Modifier, Shortcut, View},
};

impl From<&View> for ViewDto {
    fn from(value: &View) -> Self {
        match value {
            View::ForYou => Self::ForYou,
            View::ByRepository => Self::ByRepository,
        }
    }
}

impl From<&AccessScope> for AccessScopeDto {
    fn from(value: &AccessScope) -> Self {
        match value {
            AccessScope::PrivateIncluded => Self::PrivateIncluded,
            AccessScope::PublicOnly => Self::PublicOnly,
        }
    }
}

impl From<&AttentionCategory> for AttentionCategoryDto {
    fn from(value: &AttentionCategory) -> Self {
        match value {
            AttentionCategory::Respond => Self::Respond,
            AttentionCategory::Review => Self::Review,
            AttentionCategory::Approved => Self::Approved,
            AttentionCategory::TeamRequest => Self::TeamRequest,
        }
    }
}

impl From<&ReviewRequestTarget> for ReviewRequestTargetDto {
    fn from(value: &ReviewRequestTarget) -> Self {
        match value {
            ReviewRequestTarget::Me => Self::Me,
            ReviewRequestTarget::Team => Self::Team,
        }
    }
}

impl From<&Emphasis> for EmphasisDto {
    fn from(value: &Emphasis) -> Self {
        match value {
            Emphasis::Normal => Self::Normal,
            Emphasis::Quiet => Self::Quiet,
            Emphasis::Dimmed => Self::Dimmed,
        }
    }
}

impl From<&SyncPhase> for SyncPhaseDto {
    fn from(value: &SyncPhase) -> Self {
        match value {
            SyncPhase::Idle => Self::Idle,
            SyncPhase::FirstSync => Self::FirstSync,
            SyncPhase::Syncing => Self::Syncing,
        }
    }
}

impl From<&PatternKind> for PatternKindDto {
    fn from(value: &PatternKind) -> Self {
        match value {
            PatternKind::FillInTemplate => Self::FillInTemplate,
        }
    }
}

impl From<&Modifier> for ModifierDto {
    fn from(value: &Modifier) -> Self {
        match value {
            Modifier::Control => Self::Control,
            Modifier::Alt => Self::Alt,
            Modifier::Shift => Self::Shift,
            Modifier::Meta => Self::Meta,
        }
    }
}

impl From<&WaitReason> for WaitReasonDto {
    fn from(value: &WaitReason) -> Self {
        match value {
            WaitReason::MoreApprovalsNeeded => Self::MoreApprovalsNeeded,
            WaitReason::ChecksRunning => Self::ChecksRunning,
            WaitReason::Draft => Self::Draft,
            WaitReason::Computing => Self::Computing,
            WaitReason::Unknown => Self::Unknown,
        }
    }
}

impl From<&ShortcutError> for ShortcutErrorDto {
    fn from(value: &ShortcutError) -> Self {
        match value {
            ShortcutError::Clash => Self::Clash,
            ShortcutError::Unsupported => Self::Unsupported,
        }
    }
}

impl From<&PanelState> for PanelStateDto {
    fn from(value: &PanelState) -> Self {
        Self {
            locale: value.locale.tag().into(),
            access: (&value.access).into(),
            account: value.account.as_ref().map(Into::into),
            avatar_url: value.avatar_url.clone(),
            view: (&value.view).into(),
            query: value.query.words().join(" "),
            tree: (&value.tree).into(),
            sync: (&value.sync).into(),
            truncated: value.truncated,
        }
    }
}

impl From<&Account> for AccountDto {
    fn from(value: &Account) -> Self {
        Self {
            host: value.host().as_str().into(),
            login: value.login().as_str().into(),
        }
    }
}

impl From<&SyncStatus> for SyncStatusDto {
    fn from(value: &SyncStatus) -> Self {
        Self {
            phase: (&value.phase).into(),
            failure: value.failure.as_ref().map(Into::into),
            last_success: value.last_success.map(|time| time.millis()),
        }
    }
}

impl From<&DisplayTree> for DisplayTreeDto {
    fn from(value: &DisplayTree) -> Self {
        Self {
            sections: value.sections().iter().map(Into::into).collect(),
            match_count: value.match_count(),
        }
    }
}

impl From<&Section> for SectionDto {
    fn from(value: &Section) -> Self {
        Self {
            key: value.key().into(),
            count: value.count(),
            muted: value.muted(),
            collapsed: value.collapsed(),
            entries: value.entries().iter().map(Into::into).collect(),
        }
    }
}

impl From<&PullRequestRef> for PullRequestRefDto {
    fn from(value: &PullRequestRef) -> Self {
        Self {
            host: value.host().as_str().into(),
            repository: value.repository().into(),
            number: value.number(),
        }
    }
}

impl From<&RepositoryName> for RepositoryNameDto {
    fn from(value: &RepositoryName) -> Self {
        Self {
            owner: value.owner().into(),
            name: value.name().into(),
        }
    }
}

impl From<&Row> for RowDto {
    fn from(value: &Row) -> Self {
        Self {
            pull_request: value.pull_request().into(),
            title: value.title().into(),
            reference: value.reference().into(),
            emphasis: (&value.emphasis()).into(),
            new_activity: value.new_activity(),
            muted: value.muted(),
            url: value.target().as_str().into(),
            viewer_authored: value.viewer_authored(),
            sequence: value.sequence().as_ref().map(Into::into),
            actor_lines: value.actor_lines().iter().map(Into::into).collect(),
            status_line: value.status_line().map(Into::into),
        }
    }
}

impl From<&Sequence> for SequenceDto {
    fn from(value: &Sequence) -> Self {
        Self {
            position: value.position(),
            length: value.length(),
        }
    }
}

impl From<&MarkedText> for MarkedTextDto {
    fn from(value: &MarkedText) -> Self {
        Self {
            text: value.text().into(),
            ranges: utf16_ranges(value.text(), value.ranges()),
        }
    }
}

impl From<&ActorLine> for ActorLineDto {
    fn from(value: &ActorLine) -> Self {
        Self {
            activity: match value.activity() {
                ActorActivity::ReviewRequested { by, from } => ActorActivityDto::ReviewRequested {
                    by: by.into(),
                    from: from.into(),
                },
                ActorActivity::Replied {
                    by,
                    unanswered_comments,
                    excerpt,
                } => ActorActivityDto::Replied {
                    by: by.into(),
                    unanswered_comments: *unanswered_comments,
                    excerpt: excerpt.clone(),
                },
                ActorActivity::ChangesRequested { by } => {
                    ActorActivityDto::ChangesRequested { by: by.into() }
                }
                ActorActivity::Approved { by } => ActorActivityDto::Approved {
                    by: by.iter().map(Into::into).collect(),
                },
            },
            time: value.time().millis(),
            url: value.target().as_str().into(),
        }
    }
}

impl From<&StatusLine> for StatusLineDto {
    fn from(value: &StatusLine) -> Self {
        Self {
            readiness: value.readiness().into(),
            url: value.target().as_str().into(),
        }
    }
}

impl From<&PatternRule> for PatternRuleDto {
    fn from(value: &PatternRule) -> Self {
        Self {
            kind: (&value.kind()).into(),
            source: value.text().into(),
            enabled: value.enabled(),
        }
    }
}

impl From<&Shortcut> for ShortcutDto {
    fn from(value: &Shortcut) -> Self {
        Self {
            modifiers: value.modifiers().iter().map(Into::into).collect(),
            key: value.key().into(),
        }
    }
}

impl From<&(Actor, MarkedText)> for ActorDto {
    fn from(value: &(Actor, MarkedText)) -> Self {
        let (actor, name) = value;
        Self {
            login: actor.login().as_str().into(),
            avatar_url: actor.avatar_url().into(),
            name: name.into(),
        }
    }
}

impl From<&Group> for GroupDto {
    fn from(value: &Group) -> Self {
        Self {
            key: value.key().name().into(),
            label: value.key().display().into(),
            count: value.rows().len(),
            repository: value.shared_repository().map(Into::into),
            collapsed: value.collapsed(),
            rows: value.rows().iter().map(Into::into).collect(),
        }
    }
}

impl From<&SettingsState> for SettingsStateDto {
    fn from(value: &SettingsState) -> Self {
        let settings = &value.settings;
        Self {
            locale: value.locale.tag().into(),
            account: (&value.account).into(),
            scope: (&value.scope).into(),
            patterns: settings.patterns().iter().map(Into::into).collect(),
            known_bots: settings
                .known_bots()
                .bots()
                .iter()
                .map(|(login, trusted)| KnownBotDto {
                    login: login.as_str().into(),
                    trusted: *trusted,
                })
                .collect(),
            language: settings.language().into(),
            launch_at_login: settings.launch_at_login(),
            shortcut: settings.shortcut().map(Into::into),
        }
    }
}

impl From<&PanelAccess> for PanelAccessDto {
    fn from(value: &PanelAccess) -> Self {
        match value {
            PanelAccess::LoggedIn => Self::LoggedIn,
            PanelAccess::Login(state) => Self::Login {
                state: state.into(),
            },
        }
    }
}

impl From<&LoginState> for LoginStateDto {
    fn from(value: &LoginState) -> Self {
        match value {
            LoginState::Idle => Self::Idle,
            LoginState::ShowingCode(code) => Self::ShowingCode {
                user_code: code.user_code.clone(),
                verification_url: code.verification.as_str().into(),
                expires_at: code.expires_at.millis(),
            },
            LoginState::Failed(failure) => Self::Failed {
                failure: failure.into(),
            },
            LoginState::Done => Self::Done,
        }
    }
}

impl From<&LoginFailure> for LoginFailureDto {
    fn from(value: &LoginFailure) -> Self {
        match value {
            LoginFailure::Denied => Self::Denied,
            LoginFailure::MissingScope(scope) => Self::MissingScope {
                scope: scope.into(),
            },
            LoginFailure::NotConfigured => Self::NotConfigured,
            LoginFailure::Offline => Self::Offline,
            LoginFailure::Unavailable => Self::Unavailable,
        }
    }
}

impl From<&SyncFailure> for SyncFailureDto {
    fn from(value: &SyncFailure) -> Self {
        match value {
            SyncFailure::Offline => Self::Offline,
            SyncFailure::LoginExpired => Self::LoginExpired,
            SyncFailure::LoginRevoked => Self::LoginRevoked,
            SyncFailure::RateLimited(reset) => Self::RateLimited {
                reset: reset.millis(),
            },
            SyncFailure::GitHubFailing => Self::GitHubFailing,
        }
    }
}

impl From<&SectionKey> for SectionKeyDto {
    fn from(value: &SectionKey) -> Self {
        match value {
            SectionKey::Category(category) => Self::Category {
                category: category.into(),
            },
            SectionKey::Repository(repository) => Self::Repository {
                repository: repository.into(),
            },
        }
    }
}

impl From<&Entry> for EntryDto {
    fn from(value: &Entry) -> Self {
        match value {
            Entry::Row(row) => Self::Row {
                row: Box::new(row.as_ref().into()),
            },
            Entry::Group(group) => Self::Group {
                group: group.into(),
            },
        }
    }
}

impl From<&MergeReadiness> for MergeReadinessDto {
    fn from(value: &MergeReadiness) -> Self {
        match value {
            MergeReadiness::Ready {
                non_required_check_failed,
            } => Self::Ready {
                non_required_check_failed: *non_required_check_failed,
            },
            MergeReadiness::Blocked(blockers) => Self::Blocked {
                blockers: blockers.items().iter().map(Into::into).collect(),
            },
            MergeReadiness::Waiting(reasons) => Self::Waiting {
                reasons: reasons.items().iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<&Blocker> for BlockerDto {
    fn from(value: &Blocker) -> Self {
        match value {
            Blocker::Conflict => Self::Conflict,
            Blocker::FailedChecks(checks) => {
                let (named, more) = checks.listed();
                Self::FailedChecks {
                    names: named.iter().map(|check| check.name().to_owned()).collect(),
                    more,
                }
            }
            Blocker::BehindBase => Self::BehindBase,
        }
    }
}

impl From<&LanguagePreference> for LanguagePreferenceDto {
    fn from(value: &LanguagePreference) -> Self {
        match value {
            LanguagePreference::MatchSystem => Self::MatchSystem,
            LanguagePreference::Explicit(locale) => Self::Explicit {
                locale: locale.tag().into(),
            },
        }
    }
}

impl From<AccessScopeDto> for AccessScope {
    fn from(value: AccessScopeDto) -> Self {
        match value {
            AccessScopeDto::PrivateIncluded => Self::PrivateIncluded,
            AccessScopeDto::PublicOnly => Self::PublicOnly,
        }
    }
}

impl From<ViewDto> for View {
    fn from(value: ViewDto) -> Self {
        match value {
            ViewDto::ForYou => Self::ForYou,
            ViewDto::ByRepository => Self::ByRepository,
        }
    }
}

impl From<AttentionCategoryDto> for AttentionCategory {
    fn from(value: AttentionCategoryDto) -> Self {
        match value {
            AttentionCategoryDto::Respond => Self::Respond,
            AttentionCategoryDto::Review => Self::Review,
            AttentionCategoryDto::Approved => Self::Approved,
            AttentionCategoryDto::TeamRequest => Self::TeamRequest,
        }
    }
}

impl From<ModifierDto> for Modifier {
    fn from(value: ModifierDto) -> Self {
        match value {
            ModifierDto::Control => Self::Control,
            ModifierDto::Alt => Self::Alt,
            ModifierDto::Shift => Self::Shift,
            ModifierDto::Meta => Self::Meta,
        }
    }
}

impl From<PatternKindDto> for PatternKind {
    fn from(value: PatternKindDto) -> Self {
        match value {
            PatternKindDto::FillInTemplate => Self::FillInTemplate,
        }
    }
}

impl From<Slot> for SlotDto {
    fn from(value: Slot) -> Self {
        match value {
            Slot::Id => Self::Id,
            Slot::N => Self::N,
            Slot::Total => Self::Total,
        }
    }
}

impl TryFrom<RepositoryNameDto> for RepositoryName {
    type Error = ValueError;
    fn try_from(value: RepositoryNameDto) -> Result<Self, Self::Error> {
        Self::new(value.owner, value.name)
    }
}

impl TryFrom<SectionKeyDto> for SectionKey {
    type Error = ValueError;
    fn try_from(value: SectionKeyDto) -> Result<Self, Self::Error> {
        Ok(match value {
            SectionKeyDto::Category { category } => Self::Category(category.into()),
            SectionKeyDto::Repository { repository } => Self::Repository(repository.try_into()?),
        })
    }
}

impl TryFrom<CollapseKeyDto> for CollapseKey {
    type Error = ValueError;
    fn try_from(value: CollapseKeyDto) -> Result<Self, Self::Error> {
        Ok(match value {
            CollapseKeyDto::Section { section } => Self::Section(section.try_into()?),
            CollapseKeyDto::Group { section, group } => {
                Self::Group(section.try_into()?, GroupKey::new(group)?)
            }
        })
    }
}

impl From<ValueError> for CommandErrorDto {
    fn from(_: ValueError) -> Self {
        Self::InvalidInput
    }
}

impl LanguagePreferenceDto {
    pub fn resolve(self, shipped: &ShippedLocales) -> Result<LanguagePreference, ValueError> {
        Ok(match self {
            Self::MatchSystem => LanguagePreference::MatchSystem,
            Self::Explicit { locale } => {
                LanguagePreference::Explicit(Locale::new(&locale, shipped)?)
            }
        })
    }
}

impl TryFrom<ShortcutDto> for Shortcut {
    type Error = ShortcutErrorDto;
    fn try_from(value: ShortcutDto) -> Result<Self, Self::Error> {
        Self::new(
            value.modifiers.into_iter().map(Into::into).collect(),
            value.key,
        )
        .map_err(|_| ShortcutErrorDto::Unsupported)
    }
}

impl From<PatternRuleDto> for PatternRule {
    fn from(value: PatternRuleDto) -> Self {
        Self::new(value.kind.into(), value.source, value.enabled)
    }
}

impl From<TemplateError> for TemplateErrorDto {
    fn from(value: TemplateError) -> Self {
        match value {
            TemplateError::MissingId => Self::MissingId,
            TemplateError::DuplicateSlot(slot) => Self::DuplicateSlot { slot: slot.into() },
            TemplateError::TotalWithoutN => Self::TotalWithoutN,
            TemplateError::NothingBeforeId => Self::NothingBeforeId,
            TemplateError::UnknownSlot(slot) => Self::UnknownSlot { slot },
        }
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

fn utf16(text: &str, range: &std::ops::Range<usize>) -> Utf16RangeDto {
    Utf16RangeDto {
        start: text[..range.start].encode_utf16().count(),
        end: text[..range.end].encode_utf16().count(),
    }
}

fn utf16_ranges(text: &str, ranges: &[std::ops::Range<usize>]) -> Vec<Utf16RangeDto> {
    ranges.iter().map(|range| utf16(text, range)).collect()
}

impl From<RepositoryEntry> for RepositoryEntryDto {
    fn from(value: RepositoryEntry) -> Self {
        Self {
            repository: (&value.repository).into(),
            name: (&value.name).into(),
            open_pull_requests: value.open_pull_requests,
            muted: value.muted,
        }
    }
}

// Preview includes every matching snapshot entry, even when the panel filters it out.
impl From<&PreviewRows> for PreviewGroupDto {
    fn from(group: &PreviewRows) -> Self {
        Self {
            key: group.key.name().into(),
            label: group.key.display().into(),
            count: group.rows.len(),
            repository: group.shared_repository.as_ref().map(Into::into),
            members: group.rows.iter().map(Into::into).collect(),
        }
    }
}

impl From<&PatternPreviewState> for PatternPreviewDto {
    fn from(preview: &PatternPreviewState) -> Self {
        let slots = preview
            .slots
            .iter()
            .map(|(slot, range)| PatternSlotDto {
                slot: (*slot).into(),
                range: utf16(&preview.source, range),
            })
            .collect();
        let outcome = match &preview.outcome {
            PreviewOutcome::Rejected(error) => PatternOutcomeDto::Rejected {
                error: error.clone().into(),
            },
            PreviewOutcome::Result { groups, unmatched } => PatternOutcomeDto::Result {
                groups: groups.iter().map(Into::into).collect(),
                unmatched: *unmatched,
            },
        };
        Self { slots, outcome }
    }
}

#[cfg(test)]
mod tests;
