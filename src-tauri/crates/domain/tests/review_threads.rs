use crate::{
    fixtures::{login, viewer},
    strategies,
};
use pr_nudger_domain::pull_request::{
    CommentId,
    CommentState::{self, Pending, Submitted},
    ReviewThread, ThreadComment, ThreadStart,
    ViewerTookPart::{No, Yes},
};
use proptest::prelude::*;

fn state() -> impl Strategy<Value = CommentState> {
    prop_oneof![Just(Submitted), Just(Pending)]
}

fn thread_comment() -> impl Strategy<Value = (ThreadComment, CommentState)> {
    let start = (proptest::option::of(strategies::login()), state())
        .prop_map(|(author, state)| ThreadStart::new(author, state));
    (
        any::<u32>(),
        proptest::option::of(strategies::login()),
        state(),
        proptest::option::of(start),
    )
        .prop_map(|(id, author, state, start)| {
            let comment = ThreadComment::new(CommentId::new(id.to_string()), author, state, start);
            (comment, state)
        })
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn the_last_submitted_comment_is_selected(
        entries in proptest::collection::vec(thread_comment(), 0..=10),
    ) {
        let (comments, states): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
        let expected = states.iter().enumerate()
            .filter_map(|(index, state)| (*state == Submitted).then_some(index))
            .max();
        let selection = ReviewThread::select(&comments, &strategies::viewer());
        prop_assert_eq!(selection.map(|s| s.last()), expected);
    }
}

#[test]
fn participation_checks_submitted_comments_and_the_comment_they_reply_to() {
    for (first, first_state, recent, recent_state, expected) in [
        ("me", Submitted, "kim", Submitted, Yes),
        ("me", Pending, "kim", Submitted, No),
        ("kim", Submitted, "me", Submitted, Yes),
        ("kim", Submitted, "kim", Submitted, No),
        ("kim", Submitted, "me", Pending, No),
        ("me", Submitted, "kim", Pending, Yes),
    ] {
        let start = ThreadStart::new(Some(login(first)), first_state);
        let comments = [
            ThreadComment::new(
                CommentId::new("reply".into()),
                Some(login(recent)),
                recent_state,
                Some(start),
            ),
            ThreadComment::new(
                CommentId::new("last".into()),
                Some(login("kim")),
                Submitted,
                None,
            ),
        ];
        let selection = ReviewThread::select(&comments, &viewer("me")).unwrap();
        assert_eq!(selection.viewer_took_part(), expected);
    }
}
