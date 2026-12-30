use super::{GroupKey, PatternTemplate, Sequence, TemplateError, TitleMatch, sequence_order};
use crate::identity::PullRequestRef;
use std::{collections::HashMap, ops::Range};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternPreview {
    Rejected(TemplateError),
    Result {
        groups: Vec<PreviewGroup>,
        unmatched: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewGroup {
    pub key: GroupKey,
    pub members: Vec<PreviewMember>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewMember {
    pub pull_request: PullRequestRef,
    pub sequence: Option<Sequence>,
    pub matched: Range<usize>,
}

pub fn preview(source: &str, titles: &[(PullRequestRef, String)]) -> PatternPreview {
    let template = match PatternTemplate::parse(source) {
        Ok(template) => template,
        Err(error) => return PatternPreview::Rejected(error),
    };
    let mut groups = Vec::new();
    let mut indices = HashMap::new();
    let mut unmatched = 0;
    for (pull_request, title) in titles {
        let Some(TitleMatch {
            key,
            sequence,
            matched,
        }) = template.match_title(title)
        else {
            unmatched += 1;
            continue;
        };
        let index = *indices.entry(key.clone()).or_insert_with(|| {
            groups.push(PreviewGroup {
                key,
                members: Vec::new(),
            });
            groups.len() - 1
        });
        groups[index].members.push(PreviewMember {
            pull_request: pull_request.clone(),
            sequence,
            matched,
        });
    }
    for group in &mut groups {
        group
            .members
            .sort_by(|left, right| sequence_order(left.sequence, right.sequence));
    }
    PatternPreview::Result { groups, unmatched }
}
