//! A file's changes as hunks of lines, read from unified-diff text.

/// What happened to a file, with the letter `git status --short` gives it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Modified,
    Added,
    Deleted,
    Renamed,
}

impl Status {
    pub fn letter(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Deleted => "D",
            Self::Renamed => "R",
        }
    }

    /// The value of `data-status`, which the style sheet colours by.
    pub fn key(self) -> &'static str {
        match self {
            Self::Modified => "modified",
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Renamed => "renamed",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LineKind {
    Context,
    Added,
    Removed,
}

/// One line of a hunk, with its number on each side it exists on.
#[derive(Clone, PartialEq, Debug)]
pub struct DiffLine {
    pub kind: LineKind,
    pub text: String,
    pub old: Option<u32>,
    pub new: Option<u32>,
}

/// A run of changed lines and the context around them.
#[derive(Clone, PartialEq, Debug)]
pub struct Hunk {
    pub old_start: u32,
    pub new_start: u32,
    /// What `git diff` quotes after the header: the enclosing item.
    pub section: String,
    pub lines: Vec<DiffLine>,
}

impl Hunk {
    fn count(&self, kind: LineKind) -> usize {
        self.lines.iter().filter(|line| line.kind == kind).count()
    }

    pub fn added(&self) -> usize {
        self.count(LineKind::Added)
    }

    pub fn removed(&self) -> usize {
        self.count(LineKind::Removed)
    }

    /// `@@ -41,7 +41,9 @@`, with the lengths counted from the lines.
    pub fn header(&self) -> String {
        let context = self.count(LineKind::Context);
        format!(
            "@@ -{},{} +{},{} @@",
            self.old_start,
            context + self.removed(),
            self.new_start,
            context + self.added()
        )
    }
}

/// Everything that changed in one file.
#[derive(Clone, PartialEq, Debug)]
pub struct FileDiff {
    pub path: String,
    /// The path before a rename.
    pub from: Option<String>,
    pub status: Status,
    pub hunks: Vec<Hunk>,
}

impl FileDiff {
    /// Reads `text`, a file's hunks in unified form. Lengths in the headers are ignored and
    /// counted instead, so only the starts need writing down.
    pub fn parse(path: &str, from: Option<&str>, text: &str) -> Self {
        let mut hunks: Vec<Hunk> = Vec::new();
        let (mut old, mut new) = (0, 0);
        for raw in text.lines() {
            if let Some(header) = raw.strip_prefix("@@ ") {
                let (ranges, section) = header.split_once("@@").unwrap_or((header, ""));
                let mut starts = ranges.split_whitespace().map(|r| {
                    let digits = r.trim_start_matches(['-', '+']);
                    digits
                        .split(',')
                        .next()
                        .and_then(|n| n.parse().ok())
                        .unwrap_or(0)
                });
                let (old_start, new_start) =
                    (starts.next().unwrap_or(0), starts.next().unwrap_or(0));
                (old, new) = (old_start, new_start);
                hunks.push(Hunk {
                    old_start,
                    new_start,
                    section: section.trim().to_owned(),
                    lines: Vec::new(),
                });
                continue;
            }
            let Some(hunk) = hunks.last_mut() else {
                continue;
            };
            let (kind, body) = match raw.split_at_checked(1) {
                Some(("+", body)) => (LineKind::Added, body),
                Some(("-", body)) => (LineKind::Removed, body),
                Some((_, body)) => (LineKind::Context, body),
                None => (LineKind::Context, ""),
            };
            let line = DiffLine {
                kind,
                text: body.to_owned(),
                old: (kind != LineKind::Added).then_some(old),
                new: (kind != LineKind::Removed).then_some(new),
            };
            old += u32::from(kind != LineKind::Added);
            new += u32::from(kind != LineKind::Removed);
            hunk.lines.push(line);
        }
        let status = match (&hunks[..], from) {
            (_, Some(_)) => Status::Renamed,
            ([only], None) if only.old_start == 0 => Status::Added,
            ([only], None) if only.new_start == 0 => Status::Deleted,
            _ => Status::Modified,
        };
        Self {
            path: path.to_owned(),
            from: from.map(str::to_owned),
            status,
            hunks,
        }
    }

    /// Reads a patch of several files, as `git show` prints it: each file starts at its
    /// `diff --git a/<from> b/<path>` line, and a file whose two names differ was renamed.
    pub fn parse_patch(text: &str) -> Vec<Self> {
        let mut files = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find("diff --git a/") {
            let header_end = rest[at..].find('\n').map_or(rest.len(), |n| at + n);
            let header = &rest[at + "diff --git a/".len()..header_end];
            let body = &rest[header_end..];
            let next = body.find("\ndiff --git a/").map_or(body.len(), |n| n + 1);
            let (from, path) = header.split_once(" b/").unwrap_or((header, header));
            files.push(Self::parse(
                path,
                (from != path).then_some(from),
                &body[..next],
            ));
            rest = &body[next..];
        }
        files
    }

    /// The same file with only the hunks `keep` says yes to.
    pub fn subset(&self, keep: impl Fn(usize) -> bool) -> Self {
        Self {
            hunks: (0..self.hunks.len())
                .filter(|i| keep(*i))
                .map(|i| self.hunks[i].clone())
                .collect(),
            ..self.clone()
        }
    }

    pub fn added(&self) -> usize {
        self.hunks.iter().map(Hunk::added).sum()
    }

    pub fn removed(&self) -> usize {
        self.hunks.iter().map(Hunk::removed).sum()
    }

    /// The file name, after the last slash.
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// The folder, up to the last slash; empty at the top.
    pub fn dir(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(dir, _)| dir)
    }

    /// The registered language the file highlights as.
    pub fn language(&self) -> Option<&'static str> {
        match self.path.rsplit('.').next()? {
            "rs" => Some("rust"),
            "toml" => Some("toml"),
            "md" => Some("markdown"),
            "yml" | "yaml" => Some("yaml"),
            _ => None,
        }
    }
}
