use zgui::prelude::*;

/// Who wrote a message.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Author {
    /// The person using the app.
    Me,
    /// The other side of the conversation.
    Them,
}

/// Something sent along with a message.
#[derive(Clone, PartialEq, Debug)]
pub enum Attachment {
    /// A document, shown as a card with its size.
    File {
        name: &'static str,
        size: &'static str,
    },
    /// A picture, shown as a preview.
    Image { caption: &'static str, tone: u8 },
}

/// One message of a thread.
#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub id: u32,
    pub author: Author,
    pub text: String,
    pub time: String,
    /// The day heading this message sits under.
    pub day: &'static str,
    pub attachment: Option<Attachment>,
}

/// Someone to talk to.
#[derive(Clone, PartialEq, Debug)]
pub struct Contact {
    pub name: &'static str,
    pub initials: &'static str,
    /// Which chart colour the avatar takes, 1 to 5.
    pub tone: u8,
    pub online: bool,
}

/// One conversation: its contact, its messages and what is unread.
#[derive(Clone)]
pub struct Conversation {
    pub id: u32,
    pub contact: Contact,
    pub messages: RwSignal<Vec<Message>, LocalStorage>,
    pub unread: RwSignal<u32, LocalStorage>,
    pub typing: RwSignal<bool, LocalStorage>,
}

impl Conversation {
    /// The newest message, for the preview line in the list.
    pub fn last(&self) -> Option<Message> {
        self.messages.with(|messages| messages.last().cloned())
    }
}

/// What the other side answers, in turn, after a message is sent.
pub const REPLIES: &[&str] = &[
    "Sounds good to me!",
    "Let me check and get back to you in a bit.",
    "Perfect, thanks for sorting that out!",
    "Ha, love it. Ship it.",
];

fn message(id: u32, author: Author, time: &str, day: &'static str, text: &str) -> Message {
    Message {
        id,
        author,
        text: text.to_owned(),
        time: time.to_owned(),
        day,
        attachment: None,
    }
}

fn with(mut message: Message, attachment: Attachment) -> Message {
    message.attachment = Some(attachment);
    message
}

/// The conversations the messenger opens with.
pub fn conversations() -> Vec<Conversation> {
    use Author::{Me, Them};

    let seed = |id: u32, contact: Contact, unread: u32, messages: Vec<Message>| Conversation {
        id,
        contact,
        messages: RwSignal::new_local(messages),
        unread: RwSignal::new_local(unread),
        typing: RwSignal::new_local(false),
    };

    vec![
        seed(
            1,
            Contact {
                name: "Maya Patel",
                initials: "MP",
                tone: 1,
                online: true,
            },
            0,
            vec![
                message(
                    1,
                    Them,
                    "4:12 PM",
                    "Yesterday",
                    "Did the new onboarding copy land?",
                ),
                message(
                    2,
                    Me,
                    "4:20 PM",
                    "Yesterday",
                    "Merged it an hour ago, it's on staging.",
                ),
                message(
                    3,
                    Them,
                    "9:02 AM",
                    "Today",
                    "Morning! I went through the staging build.",
                ),
                message(
                    4,
                    Them,
                    "9:02 AM",
                    "Today",
                    "The flow feels much lighter now. Two small things on the invite step.",
                ),
                with(
                    message(5, Them, "9:03 AM", "Today", "Notes are in here:"),
                    Attachment::File {
                        name: "onboarding-review.pdf",
                        size: "1.2 MB",
                    },
                ),
                message(6, Me, "9:15 AM", "Today", "Nice, reading it now."),
                message(
                    7,
                    Me,
                    "9:16 AM",
                    "Today",
                    "Agree on the empty state. I'll mock up an illustration for it.",
                ),
                with(
                    message(8, Them, "9:24 AM", "Today", "Something like this?"),
                    Attachment::Image {
                        caption: "empty-state-v2.png",
                        tone: 4,
                    },
                ),
                message(
                    9,
                    Me,
                    "9:26 AM",
                    "Today",
                    "Exactly that. Can we pair on it after lunch?",
                ),
            ],
        ),
        seed(
            2,
            Contact {
                name: "Design Crew",
                initials: "DC",
                tone: 4,
                online: false,
            },
            3,
            vec![message(
                1,
                Them,
                "9:48 AM",
                "Today",
                "Liam: Figma file is updated with the new tokens",
            )],
        ),
        seed(
            3,
            Contact {
                name: "Jonas Weber",
                initials: "JW",
                tone: 2,
                online: true,
            },
            1,
            vec![message(
                1,
                Them,
                "8:31 AM",
                "Today",
                "Are we still on for the 2pm review?",
            )],
        ),
        seed(
            4,
            Contact {
                name: "Aiko Tanaka",
                initials: "AT",
                tone: 3,
                online: false,
            },
            0,
            vec![message(
                1,
                Me,
                "Yesterday",
                "Yesterday",
                "Thanks for the quick turnaround!",
            )],
        ),
        seed(
            5,
            Contact {
                name: "Carlos Mendes",
                initials: "CM",
                tone: 5,
                online: true,
            },
            0,
            vec![message(
                1,
                Them,
                "Mon",
                "Monday",
                "Invoice sent — let me know if anything's off.",
            )],
        ),
        seed(
            6,
            Contact {
                name: "Release Train",
                initials: "RT",
                tone: 2,
                online: false,
            },
            0,
            vec![message(
                1,
                Them,
                "Sun",
                "Sunday",
                "v2.4.0 is out. Changelog in #releases.",
            )],
        ),
        seed(
            7,
            Contact {
                name: "Nora Lindqvist",
                initials: "NL",
                tone: 1,
                online: false,
            },
            0,
            vec![message(1, Me, "Fri", "Friday", "Have a great trip!")],
        ),
    ]
}
