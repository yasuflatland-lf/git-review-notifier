use crate::{attention::AttentionCategory, identity::RepositoryName};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SectionKey {
    Category(AttentionCategory),
    Repository(RepositoryName),
}
