use crate::{
    activity::AbsenceSummary,
    attention::Action,
    grouping::GroupKey,
    identity::{Actor, PullRequestRef, RepositoryName},
    merge_readiness::{Blocker, MergeReadiness},
    open_target::OpenTarget,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    content: NotificationContent,
    icon: NotificationIcon,
    target: NotificationTarget,
}

impl Notification {
    pub fn new(
        content: NotificationContent,
        icon: NotificationIcon,
        target: NotificationTarget,
    ) -> Self {
        Self {
            content,
            icon,
            target,
        }
    }

    pub fn content(&self) -> &NotificationContent {
        &self.content
    }

    pub fn icon(&self) -> NotificationIcon {
        self.icon
    }

    pub fn target(&self) -> &NotificationTarget {
        &self.target
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationIcon {
    Approved,
    Mergeable,
    Reply,
    PullRequest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationTarget {
    Open(OpenTarget),
    Panel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivityDetail {
    Repository(RepositoryName),
    CommentCount(u32),
    MergeReadiness(MergeReadiness),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewRequestScope {
    Group(GroupKey, RepositoryName),
    Repository(RepositoryName),
    Repositories(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationContent {
    PullRequestActivity {
        reference: PullRequestRef,
        title: String,
        actions: Vec<(Actor, Action)>,
        detail: ActivityDetail,
    },
    BecameMergeable {
        reference: PullRequestRef,
        title: String,
    },
    BecameBlocked {
        reference: PullRequestRef,
        title: String,
        blocker: Blocker,
    },
    ReviewRequests {
        actor: Actor,
        count: u32,
        scope: ReviewRequestScope,
    },
    AbsenceSummary(AbsenceSummary),
}
