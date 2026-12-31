use crate::{identity::Login, time::Timestamp};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommittedViaWeb {
    Yes,
    No,
}

impl From<bool> for CommittedViaWeb {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl CommittedViaWeb {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeCommit {
    Yes,
    No,
}

impl From<bool> for MergeCommit {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl MergeCommit {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchCommit {
    author: Option<Login>,
    committer: Option<Login>,
    via_web: CommittedViaWeb,
    merge: MergeCommit,
    committed_at: Timestamp,
}

impl BranchCommit {
    pub fn new(
        author: Option<Login>,
        committer: Option<Login>,
        via_web: CommittedViaWeb,
        merge: MergeCommit,
        committed_at: Timestamp,
    ) -> Self {
        Self {
            author,
            committer,
            via_web,
            merge,
            committed_at,
        }
    }

    pub fn author(&self) -> Option<&Login> {
        self.author.as_ref()
    }

    pub fn committer(&self) -> Option<&Login> {
        self.committer.as_ref()
    }

    pub fn via_web(&self) -> CommittedViaWeb {
        self.via_web
    }

    pub fn merge(&self) -> MergeCommit {
        self.merge
    }

    pub fn committed_at(&self) -> Timestamp {
        self.committed_at
    }
}
