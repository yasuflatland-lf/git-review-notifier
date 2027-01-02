use pr_nudger_application::{errors::ShortcutError, session::SyncPhase};
use pr_nudger_domain::{
    attention::AttentionCategory,
    grouping::PatternKind,
    merge_readiness::WaitReason,
    pull_request::ReviewRequestTarget,
    settings::{AccessScope, Modifier, View},
};
use serde::{Deserialize, Serialize};

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum ViewDto mirrors View {
        ForYou,
        ByRepository,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum AccessScopeDto mirrors AccessScope {
        PrivateIncluded,
        PublicOnly,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum AttentionCategoryDto mirrors AttentionCategory {
        Respond,
        Review,
        Approved,
        ReviewFollowUp,
        TeamRequest,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum ReviewRequestTargetDto from ReviewRequestTarget {
        Me,
        Team,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum SyncPhaseDto from SyncPhase {
        Idle,
        FirstSync,
        Syncing,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum PatternKindDto mirrors PatternKind {
        FillInTemplate,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum ModifierDto mirrors Modifier {
        Control,
        Alt,
        Shift,
        Meta,
    }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize)]
    #[serde(rename_all = "camelCase", tag = "kind")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum WaitReasonDto from WaitReason {
        MoreApprovalsNeeded,
        ChecksRunning,
        Draft,
        Computing,
        Unknown,
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct DarkAppearanceDto {
    pub background: u8,
    pub text: u8,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct FadingDto {
    pub on: bool,
    pub days: u16,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct FadeDaysRangeDto {
    pub min: u16,
    pub max: u16,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PanelStateDto {
    pub locale: String,
    pub access: PanelAccessDto,
    pub account: Option<AccountDto>,
    pub avatar_url: Option<String>,
    /// The normalized query can differ from the text the viewer typed. The screen keeps its own input value.
    pub query: String,
    pub dark_appearance: DarkAppearanceDto,
    pub badge: u32,
    pub tree: DisplayTreeDto,
    pub sync: SyncStatusDto,
    pub truncated: bool,
    pub update: Option<UpdateDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct UpdateDto {
    pub version: String,
    pub url: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PermissionChoiceDto {
    pub scope: AccessScopeDto,
    pub scope_name: String,
    pub token_url: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct AccountDto {
    pub host: String,
    pub login: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SyncStatusDto {
    pub phase: SyncPhaseDto,
    pub failure: Option<SyncFailureDto>,
    pub last_success: Option<i64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct DisplayTreeDto {
    pub to_do: Vec<SectionDto>,
    pub watching: Vec<SectionDto>,
    pub watching_has_new_activity: bool,
    pub match_count: Option<u32>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SectionDto {
    pub key: SectionKeyDto,
    pub count: u32,
    pub muted: bool,
    pub collapsed: bool,
    pub entries: Vec<EntryDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ProgressKindDto {
    Merged,
    Reviewed,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SeriesProgressDto {
    pub kind: ProgressKindDto,
    pub done: u32,
    pub total: u32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct GroupDto {
    pub key: String,
    pub label: String,
    pub count: usize,
    pub repository: Option<RepositoryNameDto>,
    pub collapsed: bool,
    pub rows: Vec<RowDto>,
    pub progress: Option<SeriesProgressDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RepositoryTextDto {
    pub owner: MarkedTextDto,
    pub name: MarkedTextDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ReferenceTextDto {
    pub repository: Option<RepositoryTextDto>,
    pub number: MarkedTextDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RowDto {
    pub pull_request: PullRequestRefDto,
    pub title: MarkedTextDto,
    pub reference: ReferenceTextDto,
    pub new_activity: bool,
    pub muted: bool,
    pub url: String,
    pub viewer_authored: bool,
    pub sequence: Option<SequenceDto>,
    pub actor_lines: Vec<ActorLineDto>,
    pub status_line: Option<StatusLineDto>,
    pub summary: Option<RowSummaryDto>,
    pub fades_at: Option<i64>,
    pub show_reference: bool,
    pub details_matched: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RowSummaryDto {
    pub signal: RowSignalDto,
    pub blockers: Vec<BlockerDto>,
    pub lead: Option<MarkedTextDto>,
    pub others: usize,
    pub time: i64,
    pub url: String,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum RowSignalDto {
    Status { readiness: MergeReadinessDto },
    ChangesRequested,
    Replied { unanswered_comments: u32 },
    ReviewRequested { from: ReviewRequestTargetDto },
    Approved,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PullRequestRefDto {
    pub host: String,
    pub repository: RepositoryNameDto,
    pub number: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RepositoryNameDto {
    pub owner: String,
    pub name: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SequenceDto {
    pub position: u32,
    pub length: Option<u32>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct MarkedTextDto {
    pub text: String,
    pub ranges: Vec<Utf16RangeDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Utf16RangeDto {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ActorLineDto {
    pub activity: ActorActivityDto,
    pub time: i64,
    pub url: String,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ActorActivityDto {
    ReviewRequested {
        by: ActorDto,
        from: ReviewRequestTargetDto,
    },
    Replied {
        by: ActorDto,
        unanswered_comments: u32,
        excerpt: Option<String>,
    },
    ChangesRequested {
        by: ActorDto,
    },
    Approved {
        by: Vec<ActorDto>,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ActorDto {
    pub login: String,
    pub avatar_url: String,
    pub name: MarkedTextDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct StatusLineDto {
    pub readiness: MergeReadinessDto,
    pub url: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SettingsStateDto {
    pub locale: String,
    pub account: AccountDto,
    pub scope: AccessScopeDto,
    pub other_scope: AccessScopeDto,
    pub patterns: Vec<PatternRuleDto>,
    pub known_bots: Vec<KnownBotDto>,
    pub dark_appearance: DarkAppearanceDto,
    pub default_dark_appearance: DarkAppearanceDto,
    pub fading: FadingDto,
    pub fade_days_range: FadeDaysRangeDto,
    pub language: LanguagePreferenceDto,
    pub view: ViewDto,
    pub launch_at_login: bool,
    pub shortcut: Option<ShortcutDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct KnownBotDto {
    pub login: String,
    pub trusted: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ShortcutDto {
    pub modifiers: Vec<ModifierDto>,
    pub key_label: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct KeyPressDto {
    pub modifiers: Vec<ModifierDto>,
    pub code: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PatternRuleDto {
    pub kind: PatternKindDto,
    pub source: String,
    pub enabled: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PatternPreviewDto {
    pub slots: Vec<Utf16RangeDto>,
    pub outcome: PatternOutcomeDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PreviewGroupDto {
    pub key: String,
    pub label: String,
    pub count: usize,
    pub repository: Option<RepositoryNameDto>,
    pub members: Vec<RowDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RepositoryListDto {
    pub entries: Vec<RepositoryEntryDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RepositoryEntryDto {
    pub repository: RepositoryNameDto,
    pub name: MarkedTextDto,
    pub open_pull_requests: u32,
    pub muted: bool,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum PanelAccessDto {
    LoggedIn,
    Login { state: LoginStateDto },
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum LoginStateDto {
    Idle,
    ShowingCode {
        user_code: String,
        verification_url: String,
        expires_at: i64,
    },
    Failed {
        failure: LoginFailureDto,
    },
    Done,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum LoginFailureDto {
    Denied,
    MissingScope { scope: AccessScopeDto },
    NotConfigured,
    Offline,
    Unavailable,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum SyncFailureDto {
    Offline,
    LoginExpired,
    LoginRevoked,
    RateLimited { reset: i64 },
    GitHubFailing,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum SectionKeyDto {
    Category { category: AttentionCategoryDto },
    Repository { repository: RepositoryNameDto },
}

#[derive(Clone, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum CollapseKeyDto {
    Section {
        section: SectionKeyDto,
    },
    Group {
        section: SectionKeyDto,
        group: String,
    },
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum EntryDto {
    Row { row: Box<RowDto> },
    Group { group: GroupDto },
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum MergeReadinessDto {
    Ready { non_required_check_failed: bool },
    Blocked { blockers: Vec<BlockerDto> },
    Waiting { reasons: Vec<WaitReasonDto> },
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum BlockerDto {
    Conflict,
    FailedChecks { names: Vec<String>, more: u32 },
    BehindBase,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum LanguagePreferenceDto {
    MatchSystem,
    Explicit { locale: String },
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum TemplateErrorDto {
    MissingId,
    DuplicateSlot,
    TotalWithoutN,
    NothingBeforeId,
    UnknownSlot,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum PatternOutcomeDto {
    Rejected {
        error: TemplateErrorDto,
    },
    Result {
        groups: Vec<PreviewGroupDto>,
        unmatched: u32,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum CommandErrorDto {
    LoggedOut,
    InvalidInput,
    SystemFailed,
    WindowFailed,
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum LoginErrorDto {
    Failed { failure: LoginFailureDto },
}

pr_nudger_domain::mirror_enum! {
    #[derive(Clone, Serialize)]
    #[serde(rename_all = "camelCase", tag = "kind")]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
    pub enum ShortcutErrorDto from ShortcutError {
        Clash,
        Unsupported,
    }
}

#[derive(Clone, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum PatternErrorDto {
    Rejected {
        index: usize,
        error: TemplateErrorDto,
    },
    NotSaved,
}
