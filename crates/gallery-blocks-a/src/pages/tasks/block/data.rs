use gallery_kit::icons::lucide;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    Backlog,
    Todo,
    InProgress,
    Done,
    Canceled,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Label {
    Bug,
    Feature,
    Documentation,
}

/// One option of a faceted filter: its key, what it is called and its icon.
pub struct Facet {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

/// What a faceted filter needs to know about its options.
pub trait Faceted: Copy + Ord + 'static {
    fn facet(self) -> Facet;
}

impl Faceted for Status {
    fn facet(self) -> Facet {
        Status::facet(self)
    }
}

impl Faceted for Priority {
    fn facet(self) -> Facet {
        Priority::facet(self)
    }
}

impl Status {
    pub const ALL: [Self; 5] = [
        Self::Backlog,
        Self::Todo,
        Self::InProgress,
        Self::Done,
        Self::Canceled,
    ];

    pub const fn facet(self) -> Facet {
        let (key, label, icon) = match self {
            Self::Backlog => ("backlog", "Backlog", lucide::CIRCLE_DASHED),
            Self::Todo => ("todo", "Todo", lucide::CIRCLE),
            Self::InProgress => ("in-progress", "In Progress", lucide::TIMER),
            Self::Done => ("done", "Done", lucide::CIRCLE_CHECK),
            Self::Canceled => ("canceled", "Canceled", lucide::CIRCLE_X),
        };
        Facet { key, label, icon }
    }
}

impl Priority {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    pub const fn facet(self) -> Facet {
        match self {
            Self::Low => Facet {
                key: "low",
                label: "Low",
                icon: lucide::ARROW_DOWN,
            },
            Self::Medium => Facet {
                key: "medium",
                label: "Medium",
                icon: lucide::ARROW_RIGHT,
            },
            Self::High => Facet {
                key: "high",
                label: "High",
                icon: lucide::ARROW_UP,
            },
        }
    }
}

impl Label {
    pub const ALL: [Self; 3] = [Self::Bug, Self::Feature, Self::Documentation];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Bug => "bug",
            Self::Feature => "feature",
            Self::Documentation => "documentation",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Bug => "Bug",
            Self::Feature => "Feature",
            Self::Documentation => "Documentation",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|label| label.key() == key)
    }
}

/// One issue in the tracker.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub status: Status,
    pub priority: Priority,
    pub label: Label,
}

impl Task {
    pub fn code(&self) -> String {
        format!("TASK-{}", self.id)
    }
}

const TITLES: &[&str] = &[
    "Checkout total ignores the coupon after a currency switch",
    "Add keyboard shortcuts to the command palette",
    "Document the webhook retry and backoff policy",
    "Dark mode toggle flickers on first paint",
    "Support CSV export for the orders table",
    "Write a migration guide for the v2 API",
    "Avatar upload fails for HEIC images",
    "Let admins require two-factor sign-in",
    "Explain rate limits in the API reference",
    "Search results lose their highlight after paging",
    "Add a bulk archive action to the inbox",
    "Update the self-hosting guide for Postgres 17",
    "Timezone shifts due dates by one day",
    "Remember the last chosen workspace",
    "Add examples to the pagination docs",
    "Session expires while a form is open",
    "Show a usage meter for build minutes",
    "Describe the audit log retention settings",
    "Drag and drop reorders the wrong card",
    "Invite teammates by pasting a list of emails",
    "Add a troubleshooting section for SSO",
    "Charts render blank when a series is empty",
    "Allow custom domains on the starter plan",
    "Clarify the refund policy wording",
    "Notification badge never clears on mobile",
    "Add saved filters to the task table",
    "Record a walkthrough for onboarding",
    "PDF invoices cut off long addresses",
    "Snooze reminders from the notification popover",
    "Fix broken links in the changelog",
    "Sidebar state resets after a reload",
    "Offer annual billing with a discount",
    "Add a glossary of billing terms",
    "Copy link button copies the wrong URL",
    "Preview markdown in the comment editor",
    "Document the keyboard shortcuts",
];

/// A repeatable spread of statuses, priorities and labels over the titles.
pub fn tasks() -> Vec<Task> {
    TITLES
        .iter()
        .enumerate()
        .map(|(index, title)| Task {
            // Distinct for every index below 9000, because 7919 and 9000 share no factor.
            id: 1000 + (index as u32 * 7919 + 4111) % 9000,
            title: (*title).to_owned(),
            status: Status::ALL[(index * 7 + 3) % 5],
            priority: Priority::ALL[(index * 5 + 1) % 3],
            label: Label::ALL[(index * 3 + index / 4) % 3],
        })
        .collect()
}
