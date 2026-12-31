use super::{ActorLine, DisplayInput};
use crate::{
    attention::{self, AttentionCategory},
    pull_request::{PullRequestSnapshot, ReviewRequestTarget},
};
use std::cmp::Reverse;

fn unanswered_line(activity: attention::Unanswered<'_>) -> Option<ActorLine> {
    let latest = activity.comments.last();
    if let Some(review) = activity.change_request {
        let time = latest.map_or(review.time(), |c| review.time().max(c.time()));
        return Some(ActorLine::changes_requested(
            activity.by.clone(),
            time,
            review.target().clone(),
        ));
    }
    let comment = latest?;
    Some(
        ActorLine::replied(
            activity.by.clone(),
            activity.comments.len() as u32,
            Some(comment.excerpt().to_owned()),
            comment.time(),
            comment.target().clone(),
        )
        .expect("at least one unanswered comment"),
    )
}

pub(super) fn actor_lines(
    input: &DisplayInput<'_>,
    pr: &PullRequestSnapshot,
    category: AttentionCategory,
) -> Vec<ActorLine> {
    use AttentionCategory::*;
    match category {
        Respond | ReviewFollowUp => {
            let activities = if category == Respond {
                attention::unanswered_activity(pr, input.viewer, input.bots)
            } else {
                attention::group_unanswered(
                    Default::default(),
                    attention::follow_up_replies(pr, input.viewer, input.bots),
                )
            };
            let mut lines: Vec<_> = activities.into_iter().filter_map(unanswered_line).collect();
            lines.sort_by_key(|line| Reverse(line.time()));
            lines
        }
        Review | TeamRequest => {
            let request = if category == Review {
                ReviewRequestTarget::Me
            } else {
                ReviewRequestTarget::Team
            };
            vec![ActorLine::review_requested(
                pr.author().clone(),
                request,
                pr.updated_at(),
                pr.target().clone(),
            )]
        }
        Approved => {
            let mut approvals = attention::standing_approvals(pr, input.bots);
            approvals.sort_by_key(|review| Reverse(review.time()));
            let Some(newest) = approvals.first() else {
                return Vec::new();
            };
            let approvers = approvals
                .iter()
                .map(|review| review.reviewer().clone())
                .collect();
            vec![
                ActorLine::approved(approvers, newest.time(), newest.target().clone())
                    .expect("at least one approver"),
            ]
        }
    }
}
