use gallery_kit::icons::lucide;

/// The columns of the board, left to right.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Stage {
    Backlog,
    Todo,
    InProgress,
    Done,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Stage::Backlog, Stage::Todo, Stage::InProgress, Stage::Done];

    pub const fn title(self) -> &'static str {
        match self {
            Stage::Backlog => "Backlog",
            Stage::Todo => "Todo",
            Stage::InProgress => "In progress",
            Stage::Done => "Done",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Stage::Backlog => lucide::CIRCLE_DASHED,
            Stage::Todo => lucide::CIRCLE,
            Stage::InProgress => lucide::CIRCLE_DOT,
            Stage::Done => lucide::CIRCLE_CHECK,
        }
    }

    /// The name CSS selects the column's accent by.
    pub const fn key(self) -> &'static str {
        match self {
            Stage::Backlog => "backlog",
            Stage::Todo => "todo",
            Stage::InProgress => "progress",
            Stage::Done => "done",
        }
    }

    /// The neighbouring column, one step left (`-1`) or right (`1`).
    pub fn step(self, by: isize) -> Option<Stage> {
        let index = Stage::ALL.iter().position(|s| *s == self)? as isize + by;
        usize::try_from(index)
            .ok()
            .and_then(|i| Stage::ALL.get(i).copied())
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Priority {
    Low,
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub const fn title(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
            Priority::Urgent => "Urgent",
        }
    }
}

/// A coloured tag. The tone picks one of the theme's chart colours.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Label {
    pub name: &'static str,
    pub tone: u8,
}

pub const DESIGN: Label = Label {
    name: "Design",
    tone: 4,
};
pub const FRONTEND: Label = Label {
    name: "Frontend",
    tone: 1,
};
pub const BACKEND: Label = Label {
    name: "Backend",
    tone: 2,
};
pub const BUG: Label = Label {
    name: "Bug",
    tone: 5,
};
pub const RESEARCH: Label = Label {
    name: "Research",
    tone: 3,
};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Person {
    pub name: &'static str,
    pub initials: &'static str,
    pub tone: u8,
}

pub const MAYA: Person = Person {
    name: "Maya Patel",
    initials: "MP",
    tone: 1,
};
pub const JONAS: Person = Person {
    name: "Jonas Weber",
    initials: "JW",
    tone: 2,
};
pub const AIKO: Person = Person {
    name: "Aiko Tanaka",
    initials: "AT",
    tone: 3,
};
pub const LIAM: Person = Person {
    name: "Liam Brooks",
    initials: "LB",
    tone: 4,
};
pub const SOFIA: Person = Person {
    name: "Sofia Ruiz",
    initials: "SR",
    tone: 5,
};

pub const TEAM: [Person; 5] = [MAYA, JONAS, AIKO, LIAM, SOFIA];

/// One card of the board.
#[derive(Clone, PartialEq, Debug)]
pub struct Task {
    pub id: u32,
    pub code: String,
    pub title: String,
    pub stage: Stage,
    pub priority: Priority,
    pub labels: Vec<Label>,
    pub assignee: Option<Person>,
    pub due: Option<&'static str>,
    pub overdue: bool,
    pub comments: u32,
}

#[allow(clippy::too_many_arguments)]
fn task(
    id: u32,
    stage: Stage,
    priority: Priority,
    title: &str,
    labels: &[Label],
    assignee: Option<Person>,
    due: Option<&'static str>,
    comments: u32,
) -> Task {
    Task {
        id,
        code: format!("WEB-{}", 100 + id),
        title: title.to_owned(),
        stage,
        priority,
        labels: labels.to_vec(),
        assignee,
        due,
        overdue: false,
        comments,
    }
}

/// The cards the board opens with.
pub fn tasks() -> Vec<Task> {
    use Priority::{High, Low, Medium, Urgent};
    use Stage::{Backlog, Done, InProgress, Todo};

    let mut late = task(
        7,
        InProgress,
        Urgent,
        "Checkout fails when the coupon field is left empty",
        &[BUG, BACKEND],
        Some(JONAS),
        Some("Oct 14"),
        6,
    );
    late.overdue = true;

    vec![
        task(
            1,
            Backlog,
            Low,
            "Audit colour contrast on marketing pages",
            &[DESIGN],
            None,
            None,
            0,
        ),
        task(
            2,
            Backlog,
            Medium,
            "Interview five customers about pricing",
            &[RESEARCH],
            Some(SOFIA),
            None,
            2,
        ),
        task(
            3,
            Backlog,
            Low,
            "Dark mode for the docs site",
            &[FRONTEND, DESIGN],
            None,
            Some("Nov 30"),
            1,
        ),
        task(
            4,
            Todo,
            High,
            "Design the new pricing table",
            &[DESIGN],
            Some(LIAM),
            Some("Oct 21"),
            4,
        ),
        task(
            5,
            Todo,
            Medium,
            "Rate limit the public search API",
            &[BACKEND],
            Some(AIKO),
            Some("Oct 24"),
            0,
        ),
        task(
            6,
            Todo,
            Low,
            "Write release notes for 2.4",
            &[],
            Some(MAYA),
            Some("Oct 25"),
            1,
        ),
        late,
        task(
            8,
            InProgress,
            High,
            "Build the onboarding checklist",
            &[FRONTEND],
            Some(MAYA),
            Some("Oct 19"),
            3,
        ),
        task(
            9,
            InProgress,
            Medium,
            "Migrate image uploads to the CDN",
            &[BACKEND],
            Some(AIKO),
            None,
            2,
        ),
        task(
            10,
            Done,
            Medium,
            "Hero illustration for the landing page",
            &[DESIGN],
            Some(LIAM),
            None,
            5,
        ),
        task(
            11,
            Done,
            High,
            "Fix flaky login test on CI",
            &[BUG],
            Some(JONAS),
            None,
            2,
        ),
        task(
            12,
            Done,
            Low,
            "Set up the analytics dashboard",
            &[RESEARCH],
            Some(SOFIA),
            None,
            0,
        ),
    ]
}
