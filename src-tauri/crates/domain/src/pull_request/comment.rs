use crate::{
    identity::{Actor, Login, Viewer},
    open_target::OpenTarget,
    time::Timestamp,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommentId {
    value: String,
}

impl CommentId {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

/// One line from the start of a comment: whitespace runs collapsed to single spaces,
/// no leading or trailing whitespace, at most 200 characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excerpt(String);

impl Excerpt {
    pub const MAX_CHARS: usize = 200;

    /// Builds the excerpt of `text`. Every input gives an excerpt, and an excerpt's own text
    /// gives the same excerpt back.
    pub fn new(text: &str) -> Self {
        let mut line: String = text
            .split_whitespace()
            .flat_map(|word| word.chars().chain([' ']))
            .take(Self::MAX_CHARS)
            .collect();
        line.truncate(line.trim_end().len());
        Self(line)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    id: CommentId,
    author: Actor,
    time: Timestamp,
    excerpt: Excerpt,
    target: OpenTarget,
}

impl Comment {
    pub fn new(
        id: CommentId,
        author: Actor,
        time: Timestamp,
        excerpt: Excerpt,
        target: OpenTarget,
    ) -> Self {
        Self {
            id,
            author,
            time,
            excerpt,
            target,
        }
    }

    pub fn id(&self) -> &CommentId {
        &self.id
    }

    pub fn author(&self) -> &Actor {
        &self.author
    }

    pub fn time(&self) -> Timestamp {
        self.time
    }

    pub fn excerpt(&self) -> &Excerpt {
        &self.excerpt
    }

    pub fn target(&self) -> &OpenTarget {
        &self.target
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerTookPart {
    Yes,
    No,
}

impl From<bool> for ViewerTookPart {
    fn from(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }
}

impl ViewerTookPart {
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentState {
    Submitted,
    Pending,
}

/// The comment a thread reply points to through `replyTo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadStart {
    author: Option<Login>,
    state: CommentState,
}

impl ThreadStart {
    pub fn new(author: Option<Login>, state: CommentState) -> Self {
        Self { author, state }
    }
}

/// What the thread rules read from one fetched thread comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadComment {
    id: CommentId,
    author: Option<Login>,
    state: CommentState,
    start: Option<ThreadStart>,
}

impl ThreadComment {
    pub fn new(
        id: CommentId,
        author: Option<Login>,
        state: CommentState,
        start: Option<ThreadStart>,
    ) -> Self {
        Self {
            id,
            author,
            state,
            start,
        }
    }

    pub fn id(&self) -> &CommentId {
        &self.id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThreadSelection {
    last: usize,
    viewer_took_part: ViewerTookPart,
}

impl ThreadSelection {
    /// Position of the last submitted comment in the slice given to `ReviewThread::select`.
    pub fn last(&self) -> usize {
        self.last
    }

    pub fn viewer_took_part(&self) -> ViewerTookPart {
        self.viewer_took_part
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewThread {
    last_comment: Comment,
    viewer_took_part: ViewerTookPart,
}

impl ReviewThread {
    /// `None` when no comment is submitted. `comments` are oldest first.
    pub fn select(comments: &[ThreadComment], viewer: &Viewer) -> Option<ThreadSelection> {
        let last = comments
            .iter()
            .rposition(|c| c.state == CommentState::Submitted)?;
        let by_viewer = |author: &Option<Login>, state| {
            state == CommentState::Submitted && author.as_ref() == Some(viewer.account().login())
        };
        let participated = comments.iter().any(|c| {
            by_viewer(&c.author, c.state)
                || c.start
                    .as_ref()
                    .is_some_and(|start| by_viewer(&start.author, start.state))
        });
        Some(ThreadSelection {
            last,
            viewer_took_part: participated.into(),
        })
    }

    pub fn new(last_comment: Comment, viewer_took_part: ViewerTookPart) -> Self {
        Self {
            last_comment,
            viewer_took_part,
        }
    }

    pub fn last_comment(&self) -> &Comment {
        &self.last_comment
    }

    pub fn viewer_took_part(&self) -> bool {
        self.viewer_took_part.is_yes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscussionCounts {
    comments: u32,
    unresolved_threads: u32,
}

impl DiscussionCounts {
    pub fn new(comments: u32, unresolved_threads: u32) -> Self {
        Self {
            comments,
            unresolved_threads,
        }
    }

    pub fn comments(&self) -> u32 {
        self.comments
    }

    pub fn unresolved_threads(&self) -> u32 {
        self.unresolved_threads
    }
}
