use crate::error::ValueError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ReviewRequested,
    Replied,
    ChangesRequested,
    Approved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewRequestTarget {
    Me,
    Team,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AttentionCategory {
    Respond,
    Review,
    Approved,
    TeamRequest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attention {
    category: AttentionCategory,
    counted: bool,
}

impl Attention {
    pub fn new(
        category: AttentionCategory,
        counted: bool,
        muted: bool,
    ) -> Result<Self, ValueError> {
        if counted && category == AttentionCategory::TeamRequest {
            return Err(ValueError::CountedTeamRequest);
        }
        if counted && muted {
            return Err(ValueError::CountedMutedRepository);
        }
        Ok(Self { category, counted })
    }

    pub fn category(&self) -> AttentionCategory {
        self.category
    }

    pub fn counted(&self) -> bool {
        self.counted
    }
}

/// ```
/// use grn_domain::attention::BadgeCount;
/// BadgeCount::new(0);
/// ```
/// ```compile_fail,E0600
/// use grn_domain::attention::BadgeCount;
/// BadgeCount::new(-1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadgeCount {
    count: u32,
}

impl BadgeCount {
    pub fn new(count: u32) -> Self {
        Self { count }
    }

    pub fn count(&self) -> u32 {
        self.count
    }
}
