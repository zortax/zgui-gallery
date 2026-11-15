use gallery_kit::icons::lucide;

/// A folder or category in the left pane.
pub struct Folder {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

pub const FOLDERS: &[Folder] = &[
    Folder {
        id: "inbox",
        label: "Inbox",
        icon: lucide::INBOX,
    },
    Folder {
        id: "drafts",
        label: "Drafts",
        icon: lucide::FILE,
    },
    Folder {
        id: "sent",
        label: "Sent",
        icon: lucide::SEND,
    },
    Folder {
        id: "junk",
        label: "Junk",
        icon: lucide::ARCHIVE_X,
    },
    Folder {
        id: "trash",
        label: "Trash",
        icon: lucide::TRASH_2,
    },
    Folder {
        id: "archive",
        label: "Archive",
        icon: lucide::ARCHIVE,
    },
];

pub const CATEGORIES: &[Folder] = &[
    Folder {
        id: "social",
        label: "Social",
        icon: lucide::USERS,
    },
    Folder {
        id: "updates",
        label: "Updates",
        icon: lucide::CIRCLE_ALERT,
    },
    Folder {
        id: "forums",
        label: "Forums",
        icon: lucide::MESSAGES_SQUARE,
    },
    Folder {
        id: "shopping",
        label: "Shopping",
        icon: lucide::SHOPPING_CART,
    },
];

/// One email.
#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub id: u32,
    pub folder: &'static str,
    pub category: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub subject: &'static str,
    pub date: &'static str,
    pub ago: &'static str,
    pub labels: &'static [&'static str],
    pub body: &'static [&'static str],
}

impl Message {
    pub fn initials(&self) -> String {
        self.name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .collect()
    }

    pub fn preview(&self) -> String {
        self.body.join(" ")
    }
}

/// The messages that start out unread.
pub const UNREAD: &[u32] = &[1, 2, 4, 7];

pub const MESSAGES: &[Message] = &[
    Message {
        id: 1,
        folder: "inbox",
        category: "updates",
        name: "William Smith",
        email: "williamsmith@example.com",
        subject: "Meeting tomorrow",
        date: "Oct 15, 2026, 9:41 AM",
        ago: "12m",
        labels: &["meeting", "work", "important"],
        body: &[
            "Hi, let's have a meeting tomorrow to discuss the project. I've been reviewing the \
             details and have some ideas I'd like to share.",
            "It's crucial that we align on our next steps to ensure the project's success. \
             Please come prepared with any questions or insights you may have.",
            "Looking forward to our meeting!",
            "Best regards, William",
        ],
    },
    Message {
        id: 2,
        folder: "inbox",
        category: "forums",
        name: "Alice Smith",
        email: "alicesmith@example.com",
        subject: "Re: Project update",
        date: "Oct 15, 2026, 8:02 AM",
        ago: "2h",
        labels: &["work", "important"],
        body: &[
            "Thank you for the project update. It looks great! I've gone through the report, \
             and the progress is impressive. The team has done a fantastic job.",
            "I have a few minor suggestions that I'll include in the attached document. Let's \
             discuss them during our next meeting.",
            "Keep up the excellent work!",
            "Best regards, Alice",
        ],
    },
    Message {
        id: 3,
        folder: "inbox",
        category: "social",
        name: "Bob Johnson",
        email: "bobjohnson@example.com",
        subject: "Weekend plans",
        date: "Oct 14, 2026, 6:15 PM",
        ago: "1d",
        labels: &["personal"],
        body: &[
            "Any plans for the weekend? I was thinking of going hiking in the nearby mountains. \
             It's been a while since we had some outdoor fun.",
            "If you're interested, let me know, and we can plan the details. It'll be a great \
             way to unwind and enjoy nature.",
            "Looking forward to your response! Bob",
        ],
    },
    Message {
        id: 4,
        folder: "inbox",
        category: "updates",
        name: "Emily Davis",
        email: "emilydavis@example.com",
        subject: "Re: Question about budget",
        date: "Oct 13, 2026, 11:30 AM",
        ago: "2d",
        labels: &["work", "budget"],
        body: &[
            "I have a question about the budget for the upcoming project. It seems like there's \
             a discrepancy in the allocation of resources.",
            "I've reviewed the budget report and identified a few areas where we might be able \
             to optimize our spending without affecting the project's quality.",
            "I've attached a detailed analysis for your reference. Let's discuss this further \
             in our next meeting.",
            "Thanks, Emily",
        ],
    },
    Message {
        id: 5,
        folder: "inbox",
        category: "shopping",
        name: "Northwind Store",
        email: "orders@northwind.example",
        subject: "Your order has shipped",
        date: "Oct 12, 2026, 4:05 PM",
        ago: "3d",
        labels: &["shopping"],
        body: &[
            "Good news: order ORD-7845 is on its way. It should arrive within 2–3 business days.",
            "You can follow the parcel from the tracking page at any time. Thanks for shopping \
             with us!",
        ],
    },
    Message {
        id: 6,
        folder: "inbox",
        category: "social",
        name: "Sophia White",
        email: "sophiawhite@example.com",
        subject: "Team dinner",
        date: "Oct 10, 2026, 1:22 PM",
        ago: "5d",
        labels: &["social", "meeting"],
        body: &[
            "Let's have a team dinner next week to celebrate our success. We've achieved some \
             great milestones, and it's time to acknowledge our hard work.",
            "Please let me know your availability, and I'll make the arrangements. It's going \
             to be a fun evening!",
            "Cheers, Sophia",
        ],
    },
    Message {
        id: 7,
        folder: "inbox",
        category: "updates",
        name: "Daniel Johnson",
        email: "danieljohnson@example.com",
        subject: "Feedback on proposal",
        date: "Oct 8, 2026, 10:10 AM",
        ago: "1w",
        labels: &["work"],
        body: &[
            "I'd like to share some feedback on the proposal you submitted. It's impressive, and \
             I appreciate the effort you've put into it.",
            "There are a few areas where we can refine the details to make it even stronger. \
             I've attached a document with my comments.",
            "Best, Daniel",
        ],
    },
    Message {
        id: 8,
        folder: "drafts",
        category: "updates",
        name: "Ava Taylor",
        email: "avataylor@example.com",
        subject: "Re: Conference registration",
        date: "Oct 7, 2026, 3:48 PM",
        ago: "1w",
        labels: &["conference"],
        body: &[
            "I've completed the registration for the conference next month. The event promises \
             to be a great networking opportunity.",
            "Draft — remember to attach the itinerary before sending.",
        ],
    },
    Message {
        id: 9,
        folder: "sent",
        category: "updates",
        name: "Olivia Wilson",
        email: "oliviawilson@example.com",
        subject: "Vacation plans",
        date: "Oct 5, 2026, 9:00 AM",
        ago: "2w",
        labels: &["personal"],
        body: &[
            "I'll be taking a two-week vacation starting next Monday. Jonas will cover the \
             release while I'm away.",
            "See you all at the end of the month! Olivia",
        ],
    },
];
