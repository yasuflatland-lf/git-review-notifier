use super::dto::*;
use grn_application::{
    errors::ShortcutError,
    list_repositories::RepositoryEntry,
    session::{LoginFailure, LoginState, Session, SyncFailure, SyncPhase, SyncStatus},
    update_patterns::PatternError,
    view_state::{PanelAccess, PanelState, SettingsState},
};
use grn_domain::{
    attention::{Action, AttentionCategory, ReviewRequestTarget},
    display::{
        ActorLine, DisplayTree, Emphasis, Entry, MarkedText, Row, Section, SectionKey, StatusLine,
    },
    error::ValueError,
    grouping::{
        Group, GroupKey, PatternKind, PatternPreview, PatternRule, PatternTemplate, Sequence, Slot,
        TemplateError,
    },
    identity::{Account, Actor, ActorKind, PullRequestRef, RepositoryName},
    language::{LanguagePreference, Locale, ShippedLocales},
    merge_readiness::{Blocker, FailedCheck, MergeReadiness, WaitReason},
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

impl From<&Action> for ActionDto {
    fn from(value: &Action) -> Self {
        match value {
            Action::ReviewRequested => Self::ReviewRequested,
            Action::Replied => Self::Replied,
            Action::ChangesRequested => Self::ChangesRequested,
            Action::Approved => Self::Approved,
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

impl From<&ActorKind> for ActorKindDto {
    fn from(value: &ActorKind) -> Self {
        match value {
            ActorKind::Human => Self::Human,
            ActorKind::Bot => Self::Bot,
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
        let text = value.text();
        Self {
            text: text.into(),
            ranges: value
                .ranges()
                .iter()
                .map(|range| utf16(text, range))
                .collect(),
        }
    }
}

impl From<&ActorLine> for ActorLineDto {
    fn from(value: &ActorLine) -> Self {
        Self {
            actors: value.actors().iter().map(Into::into).collect(),
            action: (&value.action()).into(),
            review_request_target: value.review_request_target().as_ref().map(Into::into),
            unanswered_comments: value.unanswered_comments(),
            excerpt: value.excerpt().map(Into::into),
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

impl From<&FailedCheck> for FailedCheckDto {
    fn from(value: &FailedCheck) -> Self {
        Self {
            name: value.name().into(),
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
            kind: (&actor.kind()).into(),
            avatar_url: actor.avatar_url().into(),
            name: name.into(),
        }
    }
}

impl From<&Group> for GroupDto {
    fn from(value: &Group) -> Self {
        let key = value.key().name();
        let repository = value.rows()[0].pull_request().repository();
        Self {
            key: key.into(),
            label: value.key().display().into(),
            count: value.rows().len(),
            repository: value
                .rows()
                .iter()
                .all(|row| row.pull_request().repository() == repository)
                .then(|| repository.into()),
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
            shipped_locales: value.shipped_locales.tags().to_vec(),
            patterns: settings.patterns().iter().map(Into::into).collect(),
            muted_repositories: settings
                .muted_repositories()
                .repositories()
                .iter()
                .map(|(_, name)| name.into())
                .collect(),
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
            view: (&settings.view()).into(),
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

impl From<&CollapseKey> for CollapseKeyDto {
    fn from(value: &CollapseKey) -> Self {
        match value {
            CollapseKey::Section(section) => Self::Section {
                section: section.into(),
            },
            CollapseKey::Group(section, group) => Self::Group {
                section: section.into(),
                group: group.name().into(),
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
            Blocker::FailedChecks(checks) => Self::FailedChecks {
                checks: checks.items().iter().map(Into::into).collect(),
            },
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

impl From<RepositoryEntry> for RepositoryEntryDto {
    fn from(value: RepositoryEntry) -> Self {
        let repository = RepositoryNameDto::from(&value.repository);
        let text = format!("{}/{}", repository.owner, repository.name);
        let ranges = value
            .matched
            .iter()
            .map(|range| utf16(&text, range))
            .collect();
        Self {
            repository,
            name: MarkedTextDto { text, ranges },
            open_pull_requests: value.open_pull_requests,
            muted: value.muted,
        }
    }
}

// Preview includes every matching snapshot entry, even when the panel filters it out.
fn preview_row(
    session: &Session,
    member: grn_domain::grouping::PreviewMember,
) -> Result<RowDto, CommandErrorDto> {
    let tracked = session
        .tracked
        .as_ref()
        .ok_or(CommandErrorDto::InvalidInput)?;
    let reference = member.pull_request;
    let snapshot = tracked.snapshot().ok_or(CommandErrorDto::InvalidInput)?;
    let request = snapshot
        .pull_requests()
        .get(&reference)
        .ok_or(CommandErrorDto::InvalidInput)?;
    let repo = reference.repository();
    let text = format!("{}/{} #{}", repo.owner(), repo.name(), reference.number());
    let muted = session
        .settings
        .as_ref()
        .is_some_and(|s| s.muted_repositories().contains(&reference));
    let row = Row::new(
        reference.clone(),
        MarkedText::new(request.title().into(), vec![member.matched])?,
        MarkedText::new(text, vec![])?,
        Emphasis::Normal,
        tracked.has_new_activity(&reference),
        muted,
        request.target().clone(),
    )
    .with_viewer_authored(grn_domain::attention::viewer_is_author(
        request,
        snapshot.viewer(),
    ))
    .with_sequence(member.sequence);
    Ok((&row).into())
}

impl PatternPreviewDto {
    pub fn new(
        source: &str,
        preview: PatternPreview,
        session: &Session,
    ) -> Result<Self, CommandErrorDto> {
        let slots = PatternTemplate::slots(source)
            .into_iter()
            .map(|(slot, range)| PatternSlotDto {
                slot: slot.into(),
                range: utf16(source, &range),
            })
            .collect();
        let outcome = match preview {
            PatternPreview::Rejected(error) => PatternOutcomeDto::Rejected {
                error: error.into(),
            },
            PatternPreview::Result { groups, unmatched } => {
                let mut previews = Vec::new();
                for group in groups {
                    let repository = group.members.first().and_then(|first| {
                        let repo = first.pull_request.repository();
                        group
                            .members
                            .iter()
                            .all(|member| member.pull_request.repository() == repo)
                            .then(|| repo.into())
                    });
                    let count = group.members.len();
                    let members = group
                        .members
                        .into_iter()
                        .map(|m| preview_row(session, m))
                        .collect::<Result<_, _>>()?;
                    previews.push(PreviewGroupDto {
                        key: group.key.name().into(),
                        label: group.key.display().into(),
                        count,
                        repository,
                        members,
                    });
                }
                PatternOutcomeDto::Result {
                    groups: previews,
                    unmatched,
                }
            }
        };
        Ok(Self { slots, outcome })
    }
}

#[cfg(test)]
mod tests;
