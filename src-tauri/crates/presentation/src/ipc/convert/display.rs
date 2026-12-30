use crate::ipc::dto::{
    ActorActivityDto, ActorDto, ActorLineDto, AttentionCategoryDto, BlockerDto, DisplayTreeDto,
    EmphasisDto, EntryDto, GroupDto, MergeReadinessDto, PullRequestRefDto, RepositoryNameDto,
    ReviewRequestTargetDto, RowDto, SectionDto, SectionKeyDto, SequenceDto, StatusLineDto,
    WaitReasonDto,
};
use grn_domain::{
    attention::AttentionCategory,
    display::{
        ActorActivity, ActorLine, DisplayTree, Emphasis, Entry, Group, Row, Section, StatusLine,
    },
    grouping::Sequence,
    identity::{Actor, PullRequestRef, RepositoryName},
    marked_text::MarkedText,
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    pull_request::ReviewRequestTarget,
    section::SectionKey,
};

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
