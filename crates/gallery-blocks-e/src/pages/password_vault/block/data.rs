use gallery_kit::icons::lucide;

/// Who is signed in, as the lock screen and the header name them.
pub const ACCOUNT: &str = "jonas.becker@example.com";
/// The master password of this demo. A real vault never stores it, only a key derived from it.
pub const MASTER_PASSWORD: &str = "correct horse battery";
/// How long the vault stays open without being touched, in seconds.
pub const AUTO_LOCK: u32 = 5 * 60;
/// How long a copied secret stays on the clipboard, in seconds.
pub const CLIPBOARD_CLEAR: u32 = 30;
/// A one-time code lasts this long, in seconds (RFC 6238's default).
pub const TOTP_PERIOD: u64 = 30;
/// Passwords older than this are reported by Watchtower, in days.
pub const OLD_AFTER: u32 = 2 * 365;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum VaultId {
    Personal,
    Work,
    Shared,
}

impl VaultId {
    pub const ALL: [Self; 3] = [Self::Personal, Self::Work, Self::Shared];

    pub fn name(self) -> &'static str {
        match self {
            Self::Personal => "Personal",
            Self::Work => "Work",
            Self::Shared => "Family",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Personal => lucide::USER,
            Self::Work => lucide::BRIEFCASE,
            Self::Shared => lucide::USERS,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Login,
    Card,
    Note,
    Identity,
    SshKey,
}

impl Category {
    pub const ALL: [Self; 5] = [
        Self::Login,
        Self::Card,
        Self::Note,
        Self::Identity,
        Self::SshKey,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Login => "Logins",
            Self::Card => "Cards",
            Self::Note => "Secure notes",
            Self::Identity => "Identities",
            Self::SshKey => "SSH keys",
        }
    }

    /// The singular, for an item's own header.
    pub fn one(self) -> &'static str {
        match self {
            Self::Login => "Login",
            Self::Card => "Card",
            Self::Note => "Secure note",
            Self::Identity => "Identity",
            Self::SshKey => "SSH key",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Login => lucide::KEY_ROUND,
            Self::Card => lucide::CREDIT_CARD,
            Self::Note => lucide::STICKY_NOTE,
            Self::Identity => lucide::ID_CARD,
            Self::SshKey => lucide::SQUARE_TERMINAL,
        }
    }
}

pub const TAGS: [&str; 6] = ["dev", "email", "family", "finance", "travel", "work"];

/// How a field's value is shown and edited.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    /// The item's password: masked, with a strength meter and the generator.
    Password,
    /// Any other secret: masked until revealed.
    Concealed,
    Url,
    /// Set in a monospaced face: keys, fingerprints, numbers.
    Mono,
    /// A base32 TOTP secret. The field shows the current code, not the secret.
    Totp,
}

#[derive(Copy, Clone, Debug)]
pub struct FieldSpec {
    pub label: &'static str,
    pub kind: FieldKind,
    pub value: &'static str,
}

const fn f(label: &'static str, kind: FieldKind, value: &'static str) -> FieldSpec {
    FieldSpec { label, kind, value }
}

use FieldKind::{Concealed, Mono, Password, Text, Totp, Url};

/// One item as it was when the vault opened. Editing changes a copy of it.
#[derive(Copy, Clone, Debug)]
pub struct ItemSpec {
    pub title: &'static str,
    pub vault: VaultId,
    pub category: Category,
    /// The tile's colour, standing in for the site's icon.
    pub tile: &'static str,
    pub fields: &'static [FieldSpec],
    pub notes: &'static str,
    pub tags: &'static [&'static str],
    pub favourite: bool,
    pub modified: &'static str,
    pub created: &'static str,
    /// When the password last changed, and how many days ago that was.
    pub changed: &'static str,
    pub age: u32,
}

#[allow(clippy::too_many_arguments)]
const fn item(
    title: &'static str,
    (vault, category): (VaultId, Category),
    tile: &'static str,
    fields: &'static [FieldSpec],
    notes: &'static str,
    tags: &'static [&'static str],
    favourite: bool,
    (modified, created): (&'static str, &'static str),
    (changed, age): (&'static str, u32),
) -> ItemSpec {
    ItemSpec {
        title,
        vault,
        category,
        tile,
        fields,
        notes,
        tags,
        favourite,
        modified,
        created,
        changed,
        age,
    }
}

use Category::{Card, Identity, Login, Note, SshKey};
use VaultId::{Personal, Shared, Work};

pub const ITEMS: &[ItemSpec] = &[
    item(
        "GitHub",
        (Personal, Login),
        "#24292f",
        &[
            f("Username", Text, "jonasbecker"),
            f("Password", Password, "q7#Vt9!mZp2$Lw4kRx8e"),
            f("Website", Url, "github.com/login"),
            f("One-time password", Totp, "JBSWY3DPEHPK3PXP"),
            f(
                "Recovery codes",
                Concealed,
                "4f2a-91cd 7b3e-02aa c1d8-5e60 99b2-af13",
            ),
        ],
        "Recovery codes printed and kept in the desk drawer.",
        &["dev"],
        true,
        ("12 Sep 2026", "3 Feb 2019"),
        ("2 Nov 2025", 349),
    ),
    item(
        "Fastmail",
        (Personal, Login),
        "#0067b9",
        &[
            f("Username", Text, "jonas.becker@example.com"),
            f("Password", Password, "harbor-quilt-mosaic-ember-tundra-41"),
            f("Website", Url, "app.fastmail.com"),
            f(
                "One-time password",
                Totp,
                "KRSXG5CTMVRXEZLUKN2XAZLSKNSWG4TF",
            ),
        ],
        "",
        &["email"],
        true,
        ("2 Oct 2026", "14 Jan 2018"),
        ("2 Oct 2026", 15),
    ),
    item(
        "Deutsche Bahn",
        (Personal, Login),
        "#ec0016",
        &[
            f("Username", Text, "jonas.becker@example.com"),
            f("Password", Password, "Sommer2019!"),
            f("Website", Url, "bahn.de"),
            f("BahnCard number", Mono, "7081 4110 2297 3356"),
        ],
        "BahnCard 25, renews every March.",
        &["travel"],
        false,
        ("12 Jun 2021", "8 Apr 2016"),
        ("12 Jun 2021", 1953),
    ),
    item(
        "Booking.com",
        (Personal, Login),
        "#003b95",
        &[
            f("Username", Text, "jonas.becker@example.com"),
            f("Password", Password, "Sommer2019!"),
            f("Website", Url, "account.booking.com"),
        ],
        "",
        &["travel"],
        false,
        ("3 Aug 2022", "3 Aug 2022"),
        ("3 Aug 2022", 1536),
    ),
    item(
        "Spotify",
        (Personal, Login),
        "#1db954",
        &[
            f("Username", Text, "jonasbecker"),
            f("Password", Password, "ramen-otter-violet"),
            f("Website", Url, "accounts.spotify.com"),
        ],
        "",
        &[],
        false,
        ("19 Jan 2025", "19 Jan 2025"),
        ("19 Jan 2025", 636),
    ),
    item(
        "Visa Debit",
        (Personal, Card),
        "#1a1f71",
        &[
            f("Cardholder", Text, "JONAS BECKER"),
            f("Number", Mono, "4921 8830 1274 5562"),
            f("Expires", Mono, "09/28"),
            f("Security code", Concealed, "318"),
            f("PIN", Concealed, "4471"),
        ],
        "Lost card: call +49 69 7411 4000.",
        &["finance"],
        true,
        ("30 Aug 2025", "30 Aug 2025"),
        ("30 Aug 2025", 413),
    ),
    item(
        "Home Wi-Fi",
        (Personal, Note),
        "#7c3aed",
        &[
            f("Network", Text, "Becker-5G"),
            f("Wi-Fi password", Concealed, "plum-anvil-sketch-92"),
            f("Router", Url, "fritz.box"),
        ],
        "Guest network is Becker-Guest, same password, 2.4 GHz only. The router's admin \
        login is the Family vault item.",
        &["family"],
        false,
        ("7 May 2026", "1 Mar 2023"),
        ("7 May 2026", 163),
    ),
    item(
        "Passport",
        (Personal, Identity),
        "#0f766e",
        &[
            f("Full name", Text, "Jonas Becker"),
            f("Nationality", Text, "German"),
            f("Passport number", Concealed, "C4X7R92KT"),
            f("Issued", Mono, "03 May 2022"),
            f("Expires", Mono, "02 May 2032"),
        ],
        "Issued by Stadt Leipzig. Scan is in Documents/Travel.",
        &["travel"],
        false,
        ("3 May 2022", "3 May 2022"),
        ("3 May 2022", 1628),
    ),
    item(
        "thinkpad ed25519",
        (Personal, SshKey),
        "#334155",
        &[
            f(
                "Public key",
                Mono,
                "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIM2vQe7kq jonas@thinkpad",
            ),
            f(
                "Fingerprint",
                Mono,
                "SHA256:9f3cX1pUu0ZQh7Lr2mB8aVnE4tKd6wYsGo5iJcT",
            ),
            f(
                "Private key",
                Concealed,
                "-----BEGIN OPENSSH PRIVATE KEY----- b3BlbnNzaC1rZXktdjEAAAAA",
            ),
            f("Passphrase", Password, "Tq9!vR2#wL6@zM4$"),
        ],
        "Added to GitHub, Codeberg and the home server.",
        &["dev"],
        false,
        ("21 Feb 2024", "21 Feb 2024"),
        ("21 Feb 2024", 969),
    ),
    item(
        "Mastodon",
        (Personal, Login),
        "#6364ff",
        &[
            f("Username", Text, "@jonas@fosstodon.org"),
            f("Password", Password, "Wz4@hN8kP!e3sV7qB2xF"),
            f("Website", Url, "fosstodon.org"),
            f(
                "One-time password",
                Totp,
                "MFRGGZDFMZTWQ2LKNNWG23TPOBYXE43U",
            ),
        ],
        "",
        &[],
        false,
        ("6 Jun 2026", "11 Nov 2022"),
        ("6 Jun 2026", 133),
    ),
    item(
        "Northwind SSO",
        (Work, Login),
        "#ea580c",
        &[
            f("Username", Text, "j.becker@northwind.io"),
            f("Password", Password, "Fj8$kQ2!pZ9#mW5&vX3n"),
            f("Website", Url, "sso.northwind.io"),
            f(
                "One-time password",
                Totp,
                "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
            ),
        ],
        "Rotates every 180 days. IT helpdesk: ext. 4400.",
        &["work"],
        true,
        ("1 Sep 2026", "4 Jan 2024"),
        ("1 Sep 2026", 46),
    ),
    item(
        "AWS Console",
        (Work, Login),
        "#ff9900",
        &[
            f("Account ID", Mono, "4821-0937-1156"),
            f("Username", Text, "j.becker"),
            f("Password", Password, "aW3!xK9@rT6#pL2$mN8v"),
            f("Website", Url, "northwind-prod.signin.aws.amazon.com"),
            f(
                "One-time password",
                Totp,
                "NBSWY3DPO5XXE3DEEBQWE3DFNBQXA4DZ",
            ),
        ],
        "Production account. Use the read-only role unless deploying.",
        &["work", "dev"],
        false,
        ("14 Aug 2026", "4 Jan 2024"),
        ("14 Aug 2026", 64),
    ),
    item(
        "Grafana",
        (Work, Login),
        "#f46800",
        &[
            f("Username", Text, "jbecker"),
            f("Password", Password, "Grafana#2020"),
            f("Website", Url, "grafana.northwind.io"),
        ],
        "",
        &["work"],
        false,
        ("9 Mar 2020", "9 Mar 2020"),
        ("9 Mar 2020", 2413),
    ),
    item(
        "Staging database",
        (Work, Login),
        "#336791",
        &[
            f("Username", Text, "app_staging"),
            f("Password", Password, "Xr7#Lq2@Nz5!Vb8$Kt4w"),
            f("Host", Mono, "pg-staging.internal.northwind.io"),
            f("Port", Mono, "5432"),
            f("Database", Mono, "orders"),
        ],
        "Reset nightly from the anonymised production dump.",
        &["work", "dev"],
        false,
        ("22 Jul 2026", "18 May 2024"),
        ("22 Jul 2026", 87),
    ),
    item(
        "CI deploy key",
        (Work, SshKey),
        "#0e7490",
        &[
            f(
                "Public key",
                Mono,
                "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHk2Vt9p deploy@ci",
            ),
            f(
                "Fingerprint",
                Mono,
                "SHA256:Qk7Pz2Wm4Rb9Xs1Lc6Vn8Ty3Ue5Ja0Hd7Gf2Ko",
            ),
            f(
                "Private key",
                Concealed,
                "-----BEGIN OPENSSH PRIVATE KEY----- b3BlbnNzaC1rZXktdjEAAAAB",
            ),
        ],
        "Read-only deploy key for the orders and billing repositories.",
        &["work", "dev"],
        false,
        ("2 Apr 2025", "2 Apr 2025"),
        ("2 Apr 2025", 563),
    ),
    item(
        "Company card",
        (Work, Card),
        "#111827",
        &[
            f("Cardholder", Text, "JONAS BECKER"),
            f("Number", Mono, "5414 7720 0193 8846"),
            f("Expires", Mono, "11/27"),
            f("Security code", Concealed, "902"),
        ],
        "Travel and conferences only. Receipts go to finance@northwind.io.",
        &["work", "finance"],
        false,
        ("11 Nov 2024", "11 Nov 2024"),
        ("11 Nov 2024", 705),
    ),
    item(
        "Linear",
        (Work, Login),
        "#5e6ad2",
        &[
            f("Username", Text, "j.becker@northwind.io"),
            f("Password", Password, "Northwind2023!"),
            f("Website", Url, "linear.app/northwind"),
        ],
        "",
        &["work"],
        false,
        ("16 Feb 2023", "16 Feb 2023"),
        ("16 Feb 2023", 1339),
    ),
    item(
        "Figma",
        (Work, Login),
        "#a259ff",
        &[
            f("Username", Text, "j.becker@northwind.io"),
            f("Password", Password, "Northwind2023!"),
            f("Website", Url, "figma.com"),
        ],
        "",
        &["work"],
        false,
        ("20 Mar 2023", "20 Mar 2023"),
        ("20 Mar 2023", 1307),
    ),
    item(
        "Netflix",
        (Shared, Login),
        "#e50914",
        &[
            f("Username", Text, "family.becker@example.com"),
            f("Password", Password, "Popcorn-Tuesday"),
            f("Website", Url, "netflix.com"),
            f("Profile PIN", Concealed, "2580"),
        ],
        "Standard plan, billed to the Visa.",
        &["family"],
        false,
        ("1 Dec 2023", "1 Dec 2023"),
        ("1 Dec 2023", 1051),
    ),
    item(
        "Router admin",
        (Shared, Login),
        "#475569",
        &[
            f("Username", Text, "admin"),
            f("Password", Password, "admin1234"),
            f("Website", Url, "fritz.box"),
        ],
        "FRITZ!Box 7590, firmware 7.57.",
        &["family"],
        false,
        ("4 Oct 2019", "4 Oct 2019"),
        ("4 Oct 2019", 2570),
    ),
    item(
        "Kita portal",
        (Shared, Login),
        "#db2777",
        &[
            f("Username", Text, "becker.a"),
            f("Password", Password, "Sommer2019!"),
            f("Website", Url, "kita-sonnenschein.de/eltern"),
        ],
        "Lunch orders close Thursday 12:00.",
        &["family"],
        false,
        ("2 Sep 2024", "2 Sep 2024"),
        ("2 Sep 2024", 775),
    ),
    item(
        "Home insurance",
        (Shared, Note),
        "#16a34a",
        &[
            f("Insurer", Text, "Allianz"),
            f("Policy number", Mono, "HR-2219-487-03"),
            f("Hotline", Mono, "+49 89 3800 0"),
        ],
        "Contents and liability. Renews 1 January; excess €150.",
        &["family", "finance"],
        false,
        ("8 Jan 2026", "8 Jan 2021"),
        ("8 Jan 2026", 282),
    ),
];

/// The words the generator's memorable mode picks from: 1,024 of them, so each word is
/// exactly 10 bits. They are a sample of the EFF large wordlist (CC BY 3.0 US).
pub const WORDS: &str = include_str!("words.txt");
