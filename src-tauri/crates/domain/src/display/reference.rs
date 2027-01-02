use crate::marked_text::MarkedText;

/// The owner with its trailing slash, then the repository name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryText {
    owner: MarkedText,
    name: MarkedText,
}

impl RepositoryText {
    /// Splits the matched "owner/name" after the first slash. `None` without a slash.
    pub fn from_full_name(full_name: MarkedText) -> Option<Self> {
        let at = full_name.text().find('/')? + 1;
        let (owner, name) = full_name.split_at(at).ok()?;
        Some(Self { owner, name })
    }

    pub fn owner(&self) -> &MarkedText {
        &self.owner
    }

    pub fn name(&self) -> &MarkedText {
        &self.name
    }
}

/// `repository` is present only in the "For you" view and in the settings preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceText {
    repository: Option<RepositoryText>,
    number: MarkedText,
}

impl ReferenceText {
    pub fn new(repository: Option<RepositoryText>, number: MarkedText) -> Self {
        Self { repository, number }
    }

    pub fn repository(&self) -> Option<&RepositoryText> {
        self.repository.as_ref()
    }

    pub fn number(&self) -> &MarkedText {
        &self.number
    }

    /// True when any part holds a mark.
    pub fn is_marked(&self) -> bool {
        !self.number.ranges().is_empty()
            || self.repository().is_some_and(|repository| {
                !repository.owner.ranges().is_empty() || !repository.name.ranges().is_empty()
            })
    }
}
