use gallery_kit::icons::lucide;
use zgui::prelude::*;

/// What happened.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Comment,
    Mention,
    Review,
    Deploy,
    Invite,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Comment,
        Kind::Mention,
        Kind::Review,
        Kind::Deploy,
        Kind::Invite,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Kind::Comment => "Comments",
            Kind::Mention => "Mentions",
            Kind::Review => "Reviews",
            Kind::Deploy => "Deploys",
            Kind::Invite => "Invites",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Kind::Comment => lucide::MESSAGE_SQUARE,
            Kind::Mention => lucide::AT_SIGN,
            Kind::Review => lucide::GIT_PULL_REQUEST,
            Kind::Deploy => lucide::ROCKET,
            Kind::Invite => lucide::USER_PLUS,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Kind::Comment => "comment",
            Kind::Mention => "mention",
            Kind::Review => "review",
            Kind::Deploy => "deploy",
            Kind::Invite => "invite",
        }
    }
}

/// The day headings the feed is grouped under, newest first.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Day {
    Today,
    Yesterday,
    ThisWeek,
}

impl Day {
    pub const fn title(self) -> &'static str {
        match self {
            Day::Today => "Today",
            Day::Yesterday => "Yesterday",
            Day::ThisWeek => "Earlier this week",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Person {
    pub name: &'static str,
    pub initials: &'static str,
    pub tone: u8,
}

/// Something extra an entry shows under its sentence.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Extra {
    None,
    /// A quoted comment.
    Quote(&'static str),
    /// A pull request: its branch and whether it was merged.
    Pull {
        branch: &'static str,
        merged: bool,
    },
    /// A deploy: where it went and how long it took.
    Deploy {
        target: &'static str,
        took: &'static str,
    },
    /// An invitation that can be answered.
    Invite,
}

/// One entry of the feed. Whether it has been read is a signal of its own, so marking one
/// entry touches only that entry.
#[derive(Copy, Clone)]
pub struct Activity {
    pub id: u32,
    pub kind: Kind,
    pub actor: Person,
    pub action: &'static str,
    pub target: &'static str,
    pub extra: Extra,
    pub time: &'static str,
    pub day: Day,
    /// Whether it comes from a project you follow.
    pub following: bool,
    pub unread: RwSignal<bool, LocalStorage>,
    /// For an invite: `Some(true)` once accepted, `Some(false)` once declined.
    pub answer: RwSignal<Option<bool>, LocalStorage>,
}

const MAYA: Person = Person {
    name: "Maya Patel",
    initials: "MP",
    tone: 1,
};
const JONAS: Person = Person {
    name: "Jonas Weber",
    initials: "JW",
    tone: 2,
};
const AIKO: Person = Person {
    name: "Aiko Tanaka",
    initials: "AT",
    tone: 3,
};
const LIAM: Person = Person {
    name: "Liam Brooks",
    initials: "LB",
    tone: 4,
};
const SOFIA: Person = Person {
    name: "Sofia Ruiz",
    initials: "SR",
    tone: 5,
};
const CI: Person = Person {
    name: "Deploy bot",
    initials: "CI",
    tone: 2,
};

/// The entries the feed opens with.
pub fn activities() -> Vec<Activity> {
    use Day::{ThisWeek, Today, Yesterday};
    use Kind::{Comment, Deploy, Invite, Mention, Review};
    #[allow(clippy::type_complexity)]
    let rows: [(Kind, Person, &str, &str, Extra, &str, Day, bool, bool); 10] = [
        (
            Mention,
            MAYA,
            "mentioned you in",
            "Pricing page copy",
            Extra::Quote("Can you sanity-check the annual discount maths before we ship?"),
            "12 min ago",
            Today,
            false,
            true,
        ),
        (
            Review,
            JONAS,
            "requested your review on",
            "#482 Rate limit search",
            Extra::Pull {
                branch: "jonas/rate-limit",
                merged: false,
            },
            "40 min ago",
            Today,
            true,
            true,
        ),
        (
            Deploy,
            CI,
            "deployed",
            "website-relaunch",
            Extra::Deploy {
                target: "Production",
                took: "1m 42s",
            },
            "1 h ago",
            Today,
            true,
            true,
        ),
        (
            Comment,
            AIKO,
            "commented on",
            "Onboarding checklist",
            Extra::Quote("Love the progress ring. Could step 3 be skippable?"),
            "3 h ago",
            Today,
            false,
            false,
        ),
        (
            Invite,
            SOFIA,
            "invited you to",
            "Research Guild",
            Extra::Invite,
            "5 h ago",
            Today,
            false,
            true,
        ),
        (
            Review,
            LIAM,
            "merged",
            "#479 Hero illustration",
            Extra::Pull {
                branch: "liam/hero-art",
                merged: true,
            },
            "Yesterday, 18:20",
            Yesterday,
            true,
            false,
        ),
        (
            Comment,
            MAYA,
            "replied to your comment on",
            "Q4 roadmap",
            Extra::Quote("Agreed — let's move search to November."),
            "Yesterday, 11:05",
            Yesterday,
            false,
            false,
        ),
        (
            Mention,
            JONAS,
            "mentioned you in",
            "Incident review 10/12",
            Extra::Quote("Thanks for the quick rollback, that saved us."),
            "Yesterday, 09:40",
            Yesterday,
            false,
            false,
        ),
        (
            Deploy,
            CI,
            "deployed",
            "docs",
            Extra::Deploy {
                target: "Preview",
                took: "58s",
            },
            "Mon, 16:12",
            ThisWeek,
            true,
            false,
        ),
        (
            Comment,
            LIAM,
            "commented on",
            "Brand guidelines v3",
            Extra::None,
            "Mon, 10:30",
            ThisWeek,
            false,
            false,
        ),
    ];
    rows.into_iter()
        .enumerate()
        .map(
            |(i, (kind, actor, action, target, extra, time, day, following, unread))| Activity {
                id: i as u32 + 1,
                kind,
                actor,
                action,
                target,
                extra,
                time,
                day,
                following,
                unread: RwSignal::new_local(unread),
                answer: RwSignal::new_local(None),
            },
        )
        .collect()
}
