/// Whether someone is around.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Status {
    Online,
    Away,
    Offline,
}

impl Status {
    pub const fn key(self) -> &'static str {
        match self {
            Status::Online => "online",
            Status::Away => "away",
            Status::Offline => "offline",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Status::Online => "Online",
            Status::Away => "Away",
            Status::Offline => "Offline",
        }
    }
}

/// What someone may do in the workspace.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Role {
    Owner,
    Admin,
    Member,
    Guest,
}

impl Role {
    pub const fn label(self) -> &'static str {
        match self {
            Role::Owner => "Owner",
            Role::Admin => "Admin",
            Role::Member => "Member",
            Role::Guest => "Guest",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Role::Owner => "owner",
            Role::Admin => "admin",
            Role::Member => "member",
            Role::Guest => "guest",
        }
    }
}

/// Someone on the team.
#[derive(Clone, PartialEq, Debug)]
pub struct Person {
    pub id: u32,
    pub name: String,
    pub handle: String,
    pub initials: String,
    /// Which chart colour their avatar takes, 1 to 5.
    pub tone: u8,
    pub title: &'static str,
    pub place: &'static str,
    pub role: Role,
    pub status: Status,
    pub followers: u32,
    /// Invited and not joined yet.
    pub pending: bool,
}

#[allow(clippy::too_many_arguments)]
fn person(
    id: u32,
    name: &str,
    handle: &str,
    tone: u8,
    title: &'static str,
    place: &'static str,
    role: Role,
    status: Status,
    followers: u32,
) -> Person {
    Person {
        id,
        name: name.to_owned(),
        handle: handle.to_owned(),
        initials: initials(name),
        tone,
        title,
        place,
        role,
        status,
        followers,
        pending: false,
    }
}

/// `Maya Patel` becomes `MP`.
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// `2481` becomes `2.5k`.
pub fn compact(n: u32) -> String {
    if n >= 1000 {
        format!("{:.1}k", f64::from(n) / 1000.0)
    } else {
        n.to_string()
    }
}

/// The team, owner first.
pub fn team() -> Vec<Person> {
    use Role::{Admin, Guest, Member, Owner};
    use Status::{Away, Offline, Online};
    vec![
        person(
            1,
            "Maya Patel",
            "maya",
            1,
            "Design lead",
            "Lisbon",
            Owner,
            Online,
            2481,
        ),
        person(
            2,
            "Jonas Weber",
            "jonas",
            2,
            "Staff engineer",
            "Berlin",
            Admin,
            Online,
            1294,
        ),
        person(
            3,
            "Aiko Tanaka",
            "aiko",
            3,
            "Product designer",
            "Tokyo",
            Member,
            Away,
            876,
        ),
        person(
            4,
            "Liam Brooks",
            "liam",
            4,
            "Illustrator",
            "Bristol",
            Member,
            Offline,
            3120,
        ),
        person(
            5,
            "Sofia Ruiz",
            "sofia",
            5,
            "Researcher",
            "Madrid",
            Admin,
            Online,
            640,
        ),
        person(
            6,
            "Noah Kim",
            "noah",
            1,
            "Contract developer",
            "Seoul",
            Guest,
            Away,
            211,
        ),
    ]
}
