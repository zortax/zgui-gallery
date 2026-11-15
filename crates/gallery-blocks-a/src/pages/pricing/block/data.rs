use gallery_kit::icons::lucide;

/// How the customer pays.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Billing {
    Monthly,
    Yearly,
}

impl Billing {
    pub fn from_key(key: &str) -> Self {
        if key == "yearly" {
            Self::Yearly
        } else {
            Self::Monthly
        }
    }
}

/// One plan card.
pub struct Plan {
    pub name: &'static str,
    pub icon: &'static str,
    pub pitch: &'static str,
    /// Dollars per month when billed monthly, and when billed yearly.
    pub monthly: u32,
    pub yearly: u32,
    pub cta: &'static str,
    pub featured: bool,
    pub features: &'static [&'static str],
}

impl Plan {
    pub const fn price(&self, billing: Billing) -> u32 {
        match billing {
            Billing::Monthly => self.monthly,
            Billing::Yearly => self.yearly,
        }
    }
}

pub const PLANS: &[Plan] = &[
    Plan {
        name: "Hobby",
        icon: lucide::ZAP,
        pitch: "For side projects and trying things out.",
        monthly: 0,
        yearly: 0,
        cta: "Start for free",
        featured: false,
        features: &[
            "1 project",
            "2 collaborators",
            "1 GB storage",
            "Community support",
        ],
    },
    Plan {
        name: "Pro",
        icon: lucide::ROCKET,
        pitch: "For professionals shipping every week.",
        monthly: 24,
        yearly: 19,
        cta: "Start 14-day trial",
        featured: true,
        features: &[
            "Unlimited projects",
            "10 collaborators",
            "100 GB storage",
            "Preview deployments",
            "Email support",
        ],
    },
    Plan {
        name: "Team",
        icon: lucide::BUILDING_2,
        pitch: "For companies that need control and scale.",
        monthly: 59,
        yearly: 49,
        cta: "Contact sales",
        featured: false,
        features: &[
            "Everything in Pro",
            "Unlimited collaborators",
            "1 TB storage",
            "SSO and audit logs",
            "Priority support with SLA",
        ],
    },
];

/// What a plan offers in one row of the comparison.
#[derive(Copy, Clone)]
pub enum Offer {
    Yes,
    No,
    Text(&'static str),
}

/// One section of the comparison table: a heading and its rows.
pub struct Comparison {
    pub heading: &'static str,
    pub rows: &'static [(&'static str, [Offer; 3])],
}

pub const COMPARISON: &[Comparison] = &[
    Comparison {
        heading: "Usage",
        rows: &[
            (
                "Projects",
                [
                    Offer::Text("1"),
                    Offer::Text("Unlimited"),
                    Offer::Text("Unlimited"),
                ],
            ),
            (
                "Collaborators",
                [
                    Offer::Text("2"),
                    Offer::Text("10"),
                    Offer::Text("Unlimited"),
                ],
            ),
            (
                "Storage",
                [
                    Offer::Text("1 GB"),
                    Offer::Text("100 GB"),
                    Offer::Text("1 TB"),
                ],
            ),
            (
                "Build minutes",
                [
                    Offer::Text("500"),
                    Offer::Text("5,000"),
                    Offer::Text("25,000"),
                ],
            ),
        ],
    },
    Comparison {
        heading: "Features",
        rows: &[
            ("Custom domains", [Offer::No, Offer::Yes, Offer::Yes]),
            ("Preview deployments", [Offer::No, Offer::Yes, Offer::Yes]),
            ("Analytics", [Offer::No, Offer::Yes, Offer::Yes]),
            ("SSO and SAML", [Offer::No, Offer::No, Offer::Yes]),
            ("Audit logs", [Offer::No, Offer::No, Offer::Yes]),
        ],
    },
    Comparison {
        heading: "Support",
        rows: &[
            ("Community forum", [Offer::Yes, Offer::Yes, Offer::Yes]),
            ("Email support", [Offer::No, Offer::Yes, Offer::Yes]),
            ("Uptime SLA", [Offer::No, Offer::No, Offer::Text("99.99%")]),
        ],
    },
];

pub const FAQ: &[(&str, &str, &str)] = &[
    (
        "trial",
        "How does the free trial work?",
        "Pro starts with 14 days free. No card is needed to start, and you can pick a plan or \
         drop back to Hobby at any point during the trial.",
    ),
    (
        "switch",
        "Can I change plans later?",
        "Yes. Upgrades take effect straight away and are prorated. Downgrades apply at the end \
         of the current billing period.",
    ),
    (
        "yearly",
        "What do I save by paying yearly?",
        "About 20%. Yearly plans are billed once, up front, at the yearly monthly rate times \
         twelve.",
    ),
    (
        "seats",
        "What counts as a collaborator?",
        "Anyone you invite to a project with edit access. Viewers with read-only links are free \
         and unlimited on every plan.",
    ),
    (
        "cancel",
        "What happens if I cancel?",
        "Your projects stay online on the Hobby plan, and you can export everything at any time \
         from the settings page.",
    ),
];
