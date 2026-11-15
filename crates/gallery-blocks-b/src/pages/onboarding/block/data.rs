use gallery_kit::icons::lucide;

/// The steps of the wizard, with what each heading says.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Step {
    Account,
    Workspace,
    Invite,
    Preferences,
}

impl Step {
    pub const ALL: [Step; 4] = [
        Step::Account,
        Step::Workspace,
        Step::Invite,
        Step::Preferences,
    ];

    pub fn index(self) -> usize {
        Step::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    pub const fn title(self) -> &'static str {
        match self {
            Step::Account => "Account",
            Step::Workspace => "Workspace",
            Step::Invite => "Team",
            Step::Preferences => "Preferences",
        }
    }

    pub const fn heading(self) -> &'static str {
        match self {
            Step::Account => "Create your account",
            Step::Workspace => "Set up your workspace",
            Step::Invite => "Invite your teammates",
            Step::Preferences => "Make it yours",
        }
    }

    pub const fn lead(self) -> &'static str {
        match self {
            Step::Account => "You'll use this to sign in on every device.",
            Step::Workspace => "A workspace is where your team's projects live.",
            Step::Invite => "They'll get an email with a link to join. You can skip this.",
            Step::Preferences => "You can change all of this later in settings.",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Step::Account => lucide::USER_ROUND,
            Step::Workspace => lucide::BUILDING_2,
            Step::Invite => lucide::USERS,
            Step::Preferences => lucide::SLIDERS_HORIZONTAL,
        }
    }
}

/// Team sizes, as (value, label).
pub const TEAM_SIZES: [(&str, &str); 4] = [
    ("solo", "Just me"),
    ("small", "2–10"),
    ("medium", "11–50"),
    ("large", "51+"),
];

/// Roles a teammate can be invited as, as (value, label).
pub const ROLES: [(&str, &str); 3] = [
    ("admin", "Admin"),
    ("member", "Member"),
    ("viewer", "Viewer"),
];

/// Time zones offered, as (value, label).
pub const ZONES: [(&str, &str); 5] = [
    ("lisbon", "Lisbon (UTC+0)"),
    ("berlin", "Berlin (UTC+1)"),
    ("new-york", "New York (UTC−5)"),
    ("tokyo", "Tokyo (UTC+9)"),
    ("sydney", "Sydney (UTC+10)"),
];

/// Whether `text` looks like an email address: something, an @, and a dotted domain.
pub fn is_email(text: &str) -> bool {
    let Some((name, domain)) = text.trim().split_once('@') else {
        return false;
    };
    !name.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// `Acme Design Co.` becomes `acme-design-co`.
pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}
