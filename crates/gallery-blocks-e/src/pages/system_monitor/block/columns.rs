/// A column of the process table.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Column {
    Name,
    User,
    Cpu,
    Memory,
    Pid,
}

impl Column {
    pub const ALL: [Column; 5] = [
        Column::Name,
        Column::User,
        Column::Cpu,
        Column::Memory,
        Column::Pid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Column::Name => "Process name",
            Column::User => "User",
            Column::Cpu => "% CPU",
            Column::Memory => "Memory",
            Column::Pid => "ID",
        }
    }

    /// The column's name in the stylesheet, which gives each one its width.
    pub fn key(self) -> &'static str {
        match self {
            Column::Name => "name",
            Column::User => "user",
            Column::Cpu => "cpu",
            Column::Memory => "memory",
            Column::Pid => "pid",
        }
    }

    /// Numbers sort largest first when a column is first chosen; words sort A to Z.
    pub fn numeric(self) -> bool {
        !matches!(self, Column::Name | Column::User)
    }
}

/// Which column the table is sorted by, and which way.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Sort {
    pub column: Column,
    pub descending: bool,
}
