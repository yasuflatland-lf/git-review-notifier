use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ViewDto {
    ForYou,
    ByRepository,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum AccessScopeDto {
    PrivateIncluded,
    PublicOnly,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum AttentionCategoryDto {
    Respond,
    Review,
    Approved,
    TeamRequest,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ReviewRequestTargetDto {
    Me,
    Team,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum EmphasisDto {
    Normal,
    Quiet,
    Dimmed,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum SyncPhaseDto {
    Idle,
    FirstSync,
    Syncing,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum PatternKindDto {
    FillInTemplate,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ModifierDto {
    Control,
    Alt,
    Shift,
    Meta,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum WaitReasonDto {
    MoreApprovalsNeeded,
    ChecksRunning,
    Draft,
    Computing,
    Unknown,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum SlotDto {
    Id,
    N,
    Total,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PanelStateDto {
    pub locale: String,
    pub access: PanelAccessDto,
    pub account: Option<AccountDto>,
    pub avatar_url: Option<String>,
    pub view: ViewDto,
    /// The normalized query can differ from the text the viewer typed. The screen keeps its own input value.
    pub query: String,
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
    pub sections: Vec<SectionDto>,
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
pub struct GroupDto {
    pub key: String,
    pub label: String,
    pub count: usize,
    pub repository: Option<RepositoryNameDto>,
    pub collapsed: bool,
    pub rows: Vec<RowDto>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct RowDto {
    pub pull_request: PullRequestRefDto,
    pub title: MarkedTextDto,
    pub reference: MarkedTextDto,
    pub emphasis: EmphasisDto,
    pub new_activity: bool,
    pub muted: bool,
    pub url: String,
    pub viewer_authored: bool,
    pub sequence: Option<SequenceDto>,
    pub actor_lines: Vec<ActorLineDto>,
    pub status_line: Option<StatusLineDto>,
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
    pub patterns: Vec<PatternRuleDto>,
    pub known_bots: Vec<KnownBotDto>,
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

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ShortcutDto {
    pub modifiers: Vec<ModifierDto>,
    pub key: String,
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
    pub slots: Vec<PatternSlotDto>,
    pub outcome: PatternOutcomeDto,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PatternSlotDto {
    pub slot: SlotDto,
    pub range: Utf16RangeDto,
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
    DuplicateSlot { slot: SlotDto },
    TotalWithoutN,
    NothingBeforeId,
    UnknownSlot { slot: String },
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

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ShortcutErrorDto {
    Clash,
    Unsupported,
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
}
