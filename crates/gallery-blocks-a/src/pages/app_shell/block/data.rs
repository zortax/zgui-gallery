use gallery_kit::icons::lucide;

/// A link in the top navigation's panels.
pub struct NavLink {
    pub title: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
}

pub const PRODUCTS: &[NavLink] = &[
    NavLink {
        title: "Analytics",
        description: "Live dashboards for every metric that matters.",
        icon: lucide::CHART_COLUMN,
    },
    NavLink {
        title: "Automations",
        description: "Run workflows when your data changes.",
        icon: lucide::ZAP,
    },
    NavLink {
        title: "Security",
        description: "SSO, audit logs and fine-grained roles.",
        icon: lucide::SHIELD_CHECK,
    },
    NavLink {
        title: "Integrations",
        description: "Connect the 120+ tools your team already uses.",
        icon: lucide::BLOCKS,
    },
];

pub const SOLUTIONS: &[NavLink] = &[
    NavLink {
        title: "Startups",
        description: "Ship faster with sensible defaults.",
        icon: lucide::ROCKET,
    },
    NavLink {
        title: "Enterprise",
        description: "Scale with compliance built in.",
        icon: lucide::BUILDING_2,
    },
    NavLink {
        title: "Agencies",
        description: "Manage every client in one place.",
        icon: lucide::BRIEFCASE,
    },
    NavLink {
        title: "Education",
        description: "Free seats for classrooms.",
        icon: lucide::GRADUATION_CAP,
    },
];

pub const RESOURCES: &[NavLink] = &[
    NavLink {
        title: "Documentation",
        description: "Guides and API reference.",
        icon: lucide::BOOK_OPEN,
    },
    NavLink {
        title: "Changelog",
        description: "What shipped this week.",
        icon: lucide::SPARKLES,
    },
    NavLink {
        title: "Community",
        description: "Ask, answer and share.",
        icon: lucide::USERS,
    },
];

/// One notification in the bell's popover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub id: u32,
    pub initials: &'static str,
    pub who: &'static str,
    pub what: &'static str,
    pub target: &'static str,
    pub when: &'static str,
}

pub const NOTIFICATIONS: &[Notification] = &[
    Notification {
        id: 1,
        initials: "MR",
        who: "Maya Reyes",
        what: "commented on",
        target: "Checkout redesign",
        when: "2 min ago",
    },
    Notification {
        id: 2,
        initials: "JK",
        who: "Jonas Klein",
        what: "approved",
        target: "PR #482 · Edge cache",
        when: "18 min ago",
    },
    Notification {
        id: 3,
        initials: "AO",
        who: "Ama Owusu",
        what: "assigned you",
        target: "Billing webhook retries",
        when: "1 hour ago",
    },
    Notification {
        id: 4,
        initials: "LC",
        who: "Lin Chen",
        what: "deployed",
        target: "atlas-web to production",
        when: "Yesterday",
    },
];

/// One entry of the sidebar.
pub struct SidebarLink {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub badge: Option<&'static str>,
}

pub const WORKSPACE: &[SidebarLink] = &[
    SidebarLink {
        id: "home",
        label: "Home",
        icon: lucide::HOUSE,
        badge: None,
    },
    SidebarLink {
        id: "inbox",
        label: "Inbox",
        icon: lucide::INBOX,
        badge: Some("4"),
    },
    SidebarLink {
        id: "activity",
        label: "Activity",
        icon: lucide::ACTIVITY,
        badge: None,
    },
    SidebarLink {
        id: "calendar",
        label: "Calendar",
        icon: lucide::CALENDAR,
        badge: None,
    },
    SidebarLink {
        id: "reports",
        label: "Reports",
        icon: lucide::CHART_PIE,
        badge: None,
    },
];

/// A project in the sidebar, with the chart colour of its dot.
pub struct Project {
    pub id: &'static str,
    pub name: &'static str,
    pub tone: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        id: "atlas",
        name: "Atlas",
        tone: "1",
    },
    Project {
        id: "borealis",
        name: "Borealis",
        tone: "2",
    },
    Project {
        id: "cobalt",
        name: "Cobalt",
        tone: "4",
    },
];

/// The second-level tabs above the page.
pub const SECTIONS: &[(&str, &str)] = &[
    ("overview", "Overview"),
    ("deployments", "Deployments"),
    ("analytics", "Analytics"),
    ("logs", "Logs"),
    ("settings", "Settings"),
];

pub fn section_label(id: &str) -> &'static str {
    SECTIONS
        .iter()
        .find(|(key, _)| *key == id)
        .map_or("Overview", |(_, label)| label)
}

pub fn project_name(id: &str) -> &'static str {
    PROJECTS
        .iter()
        .find(|project| project.id == id)
        .map_or("Atlas", |project| project.name)
}

/// A deployment of the current project.
pub struct Deployment {
    pub id: &'static str,
    pub branch: &'static str,
    pub message: &'static str,
    pub status: &'static str,
    pub when: &'static str,
    pub author: &'static str,
}

pub const DEPLOYMENTS: &[Deployment] = &[
    Deployment {
        id: "dpl_9f2c",
        branch: "main",
        message: "Cache product pages at the edge",
        status: "Ready",
        when: "4m ago",
        author: "JK",
    },
    Deployment {
        id: "dpl_8a71",
        branch: "feat/checkout",
        message: "New checkout summary layout",
        status: "Building",
        when: "12m ago",
        author: "MR",
    },
    Deployment {
        id: "dpl_7d03",
        branch: "fix/webhooks",
        message: "Retry billing webhooks with backoff",
        status: "Failed",
        when: "1h ago",
        author: "AO",
    },
    Deployment {
        id: "dpl_6b4e",
        branch: "main",
        message: "Upgrade image pipeline",
        status: "Ready",
        when: "3h ago",
        author: "LC",
    },
];
