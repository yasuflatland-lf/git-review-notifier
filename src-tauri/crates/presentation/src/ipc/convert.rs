mod display;
mod errors;
mod inputs;
mod preview;
mod session;
mod settings;
mod text;

#[cfg(test)]
use super::dto::*;
#[cfg(test)]
use grn_application::{
    errors::ShortcutError,
    list_repositories::RepositoryEntry,
    session::{LoginFailure, LoginState, SyncFailure, SyncPhase, SyncStatus},
    view_state::{PanelAccess, PanelState, SettingsState},
};
#[cfg(test)]
use grn_domain::{
    attention::AttentionCategory,
    display::{ActorActivity, ActorLine, DisplayTree, Emphasis, Entry, Group, Row, StatusLine},
    grouping::{PatternKind, PatternRule, Sequence, Slot, TemplateError},
    identity::{Account, Actor, PullRequestRef, RepositoryName},
    language::LanguagePreference,
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    pull_request::ReviewRequestTarget,
    section::SectionKey,
    settings::{AccessScope, CollapseKey, Modifier, Shortcut, View},
};
#[cfg(test)]
use text::{utf16, utf16_ranges};

#[cfg(test)]
mod tests;
