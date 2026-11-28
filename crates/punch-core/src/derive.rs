use crate::model::{Column, GhCache, Kind};
pub fn column(kind: Kind, cache: Option<&GhCache>) -> Column {
    let Some(c) = cache else { return Column::Todo };
    if (kind == Kind::Pr && c.state == "MERGED")
        || (kind == Kind::Issue
            && c.state == "CLOSED"
            && c.linked_pr_state.as_deref() == Some("MERGED"))
    {
        return Column::Shipped;
    }
    if c.state == "CLOSED" {
        return Column::Done;
    }
    let (state, draft, review) = if kind == Kind::Pr {
        (
            Some(c.state.as_str()),
            c.is_draft,
            c.review_decision.as_deref(),
        )
    } else {
        (
            c.linked_pr_state.as_deref(),
            c.linked_pr_draft,
            c.linked_pr_review.as_deref(),
        )
    };
    if state == Some("OPEN") {
        if review == Some("CHANGES_REQUESTED") {
            return Column::Doing;
        }
        return if draft == Some(true) {
            Column::Doing
        } else {
            Column::Review
        };
    }
    if kind == Kind::Issue && c.state == "OPEN" && !c.assignees.is_empty() {
        Column::Doing
    } else {
        Column::Todo
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_matching_rule_wins_for_cards_and_linked_prs() {
        let card = |state: &str| GhCache {
            state: state.into(),
            assignees: vec![],
            is_draft: Some(false),
            review_decision: None,
            linked_pr_number: None,
            linked_pr_state: None,
            linked_pr_draft: Some(false),
            linked_pr_review: None,
            url: String::new(),
            fetched_at: String::new(),
        };
        let cases = [
            (
                Kind::Issue,
                GhCache {
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("MERGED".into()),
                    ..card("CLOSED")
                },
                Column::Shipped,
            ),
            (Kind::Pr, card("MERGED"), Column::Shipped),
            (
                Kind::Issue,
                GhCache {
                    assignees: vec!["keith".into()],
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("OPEN".into()),
                    linked_pr_review: Some("CHANGES_REQUESTED".into()),
                    ..card("CLOSED")
                },
                Column::Done,
            ),
            (
                Kind::Pr,
                GhCache {
                    review_decision: Some("CHANGES_REQUESTED".into()),
                    ..card("CLOSED")
                },
                Column::Done,
            ),
            (
                Kind::Pr,
                GhCache {
                    review_decision: Some("CHANGES_REQUESTED".into()),
                    ..card("OPEN")
                },
                Column::Doing,
            ),
            (
                Kind::Issue,
                GhCache {
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("OPEN".into()),
                    linked_pr_review: Some("CHANGES_REQUESTED".into()),
                    ..card("OPEN")
                },
                Column::Doing,
            ),
            (Kind::Pr, card("OPEN"), Column::Review),
            (
                Kind::Issue,
                GhCache {
                    assignees: vec!["keith".into()],
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("OPEN".into()),
                    ..card("OPEN")
                },
                Column::Review,
            ),
            (
                Kind::Pr,
                GhCache {
                    is_draft: Some(true),
                    ..card("OPEN")
                },
                Column::Doing,
            ),
            (
                Kind::Issue,
                GhCache {
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("OPEN".into()),
                    linked_pr_draft: Some(true),
                    ..card("OPEN")
                },
                Column::Doing,
            ),
            (
                Kind::Issue,
                GhCache {
                    assignees: vec!["keith".into()],
                    ..card("OPEN")
                },
                Column::Doing,
            ),
            (Kind::Issue, card("OPEN"), Column::Todo),
            (
                Kind::Issue,
                GhCache {
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("CLOSED".into()),
                    ..card("OPEN")
                },
                Column::Todo,
            ),
            (
                Kind::Issue,
                GhCache {
                    linked_pr_number: Some(42),
                    linked_pr_state: Some("MERGED".into()),
                    ..card("OPEN")
                },
                Column::Todo,
            ),
        ];
        for (kind, cache, expected) in cases {
            assert_eq!(column(kind, Some(&cache)), expected, "{kind:?}: {cache:?}");
        }
        assert_eq!(column(Kind::Issue, None), Column::Todo);
    }
}
