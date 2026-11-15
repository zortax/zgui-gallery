//! The repository the client opens: `emberdb`, an embedded LSM key-value store, a year into
//! its life. Sixty commits on five branches, two remotes, five tags and two stashes.

/// Someone who writes commits.
pub struct Author {
    pub name: &'static str,
    pub email: &'static str,
    pub initials: &'static str,
}

#[rustfmt::skip]
pub const AUTHORS: &[Author] = &[
    Author { name: "Maren Holt", email: "maren@emberdb.dev", initials: "MH" },
    Author { name: "Tomás Ferreira", email: "tomas.ferreira@hey.com", initials: "TF" },
    Author { name: "Priya Raman", email: "priya@raman.io", initials: "PR" },
    Author { name: "Jonas Weber", email: "jweber@posteo.de", initials: "JW" },
    Author { name: "Aiko Tanaka", email: "aiko.t@fastmail.com", initials: "AT" },
    Author { name: "dependabot[bot]", email: "support@github.com", initials: "DB" },
];

/// The authors by their place in `AUTHORS`.
pub const MAREN: u8 = 0;
pub const TOMAS: u8 = 1;
pub const PRIYA: u8 = 2;
pub const JONAS: u8 = 3;
pub const AIKO: u8 = 4;
pub const DEPENDABOT: u8 = 5;

/// Who is sitting at this clone.
pub const ME: u8 = PRIYA;

pub const REPO_NAME: &str = "emberdb";
pub const REPO_PATH: &str = "~/src/emberdb";

/// The present, as far as this client is concerned.
pub const NOW: &str = "2026-10-17 10:24";

/// One commit as written down: a short key the others name it by, its parents' keys, who and
/// when, the message, and what it changed as `git show` prints it: a `diff --git` line for each
/// file, then the file's hunks.
pub struct Seed {
    pub key: &'static str,
    pub parents: &'static [&'static str],
    pub author: u8,
    pub when: &'static str,
    pub subject: &'static str,
    pub body: &'static str,
    pub diff: &'static str,
}

/// The local branches: name, the commit it points at, and the branch it tracks.
#[rustfmt::skip]
pub const BRANCHES: &[(&str, &str, Option<&str>)] = &[
    ("feature/bloom-filters", "c60", Some("origin/feature/bloom-filters")),
    ("feature/range-delete", "c41", Some("origin/feature/range-delete")),
    ("fix/wal-fsync", "c31", Some("origin/fix/wal-fsync")),
    ("main", "c56", Some("origin/main")),
    ("release/0.3", "c28", Some("origin/release/0.3")),
];

/// The branch checked out when the client opens.
pub const HEAD: &str = "feature/bloom-filters";

/// The remotes, with where they live.
pub const REMOTES: &[(&str, &str)] = &[
    ("origin", "github.com/priya-raman/emberdb"),
    ("upstream", "github.com/emberdb/emberdb"),
];

/// The remote-tracking branches, as `remote/name`.
pub const REMOTE_BRANCHES: &[(&str, &str)] = &[
    ("origin/feature/bloom-filters", "c58"),
    ("origin/feature/range-delete", "c37"),
    ("origin/fix/wal-fsync", "c31"),
    ("origin/main", "c56"),
    ("origin/release/0.3", "c28"),
    ("upstream/main", "c56"),
];

pub const TAGS: &[(&str, &str)] = &[
    ("v0.4.0-rc.1", "c43"),
    ("v0.3.1", "c28"),
    ("v0.3.0", "c24"),
    ("v0.2.0", "c16"),
    ("v0.1.0", "c09"),
];

/// The stashes, newest first: the message, and which entries of `worktree::STASHED` they
/// hold. A word of the message that is a commit's key is shown as that commit's short hash.
#[rustfmt::skip]
pub const STASHES: &[(&str, &[usize])] = &[
    ("WIP on feature/range-delete: c41 Fragment overlapping tombstones", &[0]),
    ("On main: try 4 KiB data blocks", &[1]),
];
