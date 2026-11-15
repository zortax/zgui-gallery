//! Names and places the generated users are made of.

/// Countries, each with how common it is among sign-ups and the names its users have.
pub static COUNTRIES: &[((&str, Pool), u32)] = &[
    (("US", Pool::English), 22),
    (("DE", Pool::German), 12),
    (("GB", Pool::English), 9),
    (("IN", Pool::Indian), 8),
    (("FR", Pool::French), 7),
    (("BR", Pool::Iberian), 6),
    (("CA", Pool::English), 5),
    (("NL", Pool::German), 4),
    (("JP", Pool::Japanese), 4),
    (("ES", Pool::Iberian), 4),
    (("AU", Pool::English), 4),
    (("SE", Pool::German), 3),
    (("PL", Pool::German), 3),
    (("MX", Pool::Iberian), 3),
    (("IE", Pool::English), 2),
    (("CH", Pool::German), 2),
    (("AT", Pool::German), 2),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pool {
    English,
    German,
    French,
    Iberian,
    Indian,
    Japanese,
}

impl Pool {
    pub fn first_names(self) -> &'static [&'static str] {
        match self {
            Self::English => &[
                "James", "Olivia", "Liam", "Emma", "Noah", "Ava", "Ethan", "Sophia", "Mason",
                "Chloe", "Lucas", "Grace", "Owen", "Hannah", "Jack", "Ella", "Ryan", "Megan",
            ],
            Self::German => &[
                "Lukas", "Anna", "Jonas", "Lea", "Felix", "Marie", "Paul", "Sophie", "Tim", "Lena",
                "Niklas", "Laura", "Jan", "Julia", "Moritz", "Katrin", "Stefan", "Maja",
            ],
            Self::French => &[
                "Louis", "Camille", "Hugo", "Manon", "Jules", "Chloé", "Léo", "Inès", "Arthur",
                "Léa", "Nathan", "Zoé",
            ],
            Self::Iberian => &[
                "Mateo",
                "Lucía",
                "Diego",
                "Sofía",
                "Pablo",
                "Valentina",
                "João",
                "Ana",
                "Gabriel",
                "Mariana",
                "Javier",
                "Carmen",
            ],
            Self::Indian => &[
                "Aarav", "Diya", "Vihaan", "Ananya", "Arjun", "Priya", "Rohan", "Isha", "Kabir",
                "Meera", "Aditya", "Sneha",
            ],
            Self::Japanese => &[
                "Haruto", "Yui", "Sota", "Aoi", "Ren", "Hina", "Yuto", "Sakura", "Kaito", "Mei",
            ],
        }
    }

    pub fn last_names(self) -> &'static [&'static str] {
        match self {
            Self::English => &[
                "Smith", "Johnson", "Brown", "Taylor", "Wilson", "Clarke", "Walker", "Hughes",
                "Murphy", "Bennett", "Price", "Turner", "Collins", "Reed",
            ],
            Self::German => &[
                "Müller",
                "Schmidt",
                "Schneider",
                "Fischer",
                "Weber",
                "Becker",
                "Hoffmann",
                "Wagner",
                "Koch",
                "Richter",
                "Klein",
                "Wolf",
                "Neumann",
                "Braun",
            ],
            Self::French => &[
                "Martin", "Bernard", "Dubois", "Durand", "Lefebvre", "Moreau", "Laurent", "Simon",
                "Michel", "Garnier",
            ],
            Self::Iberian => &[
                "García",
                "Fernández",
                "López",
                "Martínez",
                "Silva",
                "Santos",
                "Oliveira",
                "Pereira",
                "Romero",
                "Torres",
            ],
            Self::Indian => &[
                "Sharma", "Patel", "Iyer", "Reddy", "Nair", "Gupta", "Singh", "Mehta", "Rao",
                "Kapoor",
            ],
            Self::Japanese => &[
                "Sato",
                "Suzuki",
                "Takahashi",
                "Tanaka",
                "Watanabe",
                "Ito",
                "Yamamoto",
                "Nakamura",
                "Kobayashi",
            ],
        }
    }
}

pub static DOMAINS: &[(&str, u32)] = &[
    ("gmail.com", 34),
    ("outlook.com", 9),
    ("icloud.com", 7),
    ("proton.me", 4),
    ("yahoo.com", 4),
    ("gmx.de", 3),
    ("acme.io", 3),
    ("northwind.com", 3),
    ("fastmail.com", 2),
    ("hey.com", 2),
];

pub static REFERRERS: &[&str] = &[
    "google",
    "news.ycombinator.com",
    "producthunt.com",
    "linkedin.com",
    "github.com",
    "newsletter",
    "partner:stripe",
    "reddit.com/r/dataengineering",
    "twitter.com",
];

pub static EVENTS: &[(&str, u32)] = &[
    ("page_view", 52),
    ("click", 18),
    ("query_run", 10),
    ("login", 6),
    ("export_csv", 4),
    ("checkout_started", 3),
    ("checkout_completed", 2),
    ("signup", 3),
    ("error", 2),
];

pub static PATHS: &[&str] = &[
    "/dashboard",
    "/reports/retention",
    "/reports/funnels",
    "/queries/new",
    "/queries/1842",
    "/settings/billing",
    "/settings/team",
    "/docs/getting-started",
    "/integrations/snowflake",
    "/pricing",
];

pub static BROWSERS: &[&str] = &[
    "Chrome 129",
    "Firefox 131",
    "Safari 18.0",
    "Edge 129",
    "Arc 1.62",
];

/// A name without accents or spaces, for an email address.
pub fn ascii(name: &str) -> String {
    name.chars()
        .filter_map(|c| match c {
            'ä' => Some('a'),
            'ö' => Some('o'),
            'ü' => Some('u'),
            'é' | 'è' => Some('e'),
            'í' => Some('i'),
            'ó' => Some('o'),
            'ã' | 'á' => Some('a'),
            ' ' => None,
            c => Some(c.to_ascii_lowercase()),
        })
        .collect()
}
