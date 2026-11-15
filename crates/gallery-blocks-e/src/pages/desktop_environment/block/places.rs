//! The home folder: the places the Files window shows, and the files the terminal lists and
//! prints. Both read this one table, so `ls ~/Downloads` and the Downloads place agree.

use gallery_kit::icons::lucide;

/// A folder Files can show.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Home,
    Desktop,
    Documents,
    Downloads,
    Pictures,
    Music,
    Projects,
    Gallery,
    Trash,
}

/// What kind of file an entry is, which decides its icon and colour.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder,
    Text,
    Code,
    Image,
    Audio,
    Archive,
    Document,
    Disk,
}

/// One file or folder.
#[derive(Copy, Clone, Debug)]
pub struct Entry {
    pub name: &'static str,
    pub kind: Kind,
    /// The folder a folder opens, when Files can show it.
    pub opens: Option<Place>,
}

/// An entry as Files lists it, which may also be a folder made on the desktop at run time.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    pub opens: Option<Place>,
}

impl From<&Entry> for Item {
    fn from(entry: &Entry) -> Self {
        Self {
            name: entry.name.to_owned(),
            kind: entry.kind,
            opens: entry.opens,
        }
    }
}

const fn folder(name: &'static str, opens: Option<Place>) -> Entry {
    Entry {
        name,
        kind: Kind::Folder,
        opens,
    }
}

const fn file(name: &'static str, kind: Kind) -> Entry {
    Entry {
        name,
        kind,
        opens: None,
    }
}

impl Place {
    /// The places in the sidebar, in order.
    pub const SIDEBAR: [Place; 7] = [
        Place::Home,
        Place::Desktop,
        Place::Documents,
        Place::Downloads,
        Place::Pictures,
        Place::Projects,
        Place::Trash,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Place::Home => "Home",
            Place::Desktop => "Desktop",
            Place::Documents => "Documents",
            Place::Downloads => "Downloads",
            Place::Pictures => "Pictures",
            Place::Music => "Music",
            Place::Projects => "Projects",
            Place::Gallery => "zgui-gallery",
            Place::Trash => "Trash",
        }
    }

    /// Where it is, as the terminal writes it.
    pub fn path(self) -> &'static str {
        match self {
            Place::Home => "~",
            Place::Desktop => "~/Desktop",
            Place::Documents => "~/Documents",
            Place::Downloads => "~/Downloads",
            Place::Pictures => "~/Pictures",
            Place::Music => "~/Music",
            Place::Projects => "~/Projects",
            Place::Gallery => "~/Projects/zgui-gallery",
            Place::Trash => "trash:///",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Place::Home => lucide::HOUSE,
            Place::Desktop => lucide::MONITOR,
            Place::Documents => lucide::FILE_TEXT,
            Place::Downloads => lucide::DOWNLOAD,
            Place::Pictures => lucide::IMAGE,
            Place::Music => lucide::MUSIC,
            Place::Projects | Place::Gallery => lucide::FOLDER_GIT_2,
            Place::Trash => lucide::TRASH_2,
        }
    }

    /// The folder above, for the Back button.
    pub fn parent(self) -> Option<Place> {
        match self {
            Place::Home | Place::Trash => None,
            Place::Gallery => Some(Place::Projects),
            _ => Some(Place::Home),
        }
    }

    pub fn entries(self) -> &'static [Entry] {
        match self {
            Place::Home => HOME,
            Place::Desktop => DESKTOP,
            Place::Documents => DOCUMENTS,
            Place::Downloads => DOWNLOADS,
            Place::Pictures => PICTURES,
            Place::Music => MUSIC,
            Place::Projects => PROJECTS,
            Place::Gallery => GALLERY,
            Place::Trash => TRASH,
        }
    }

    /// The place at a terminal path, `~/Projects` or `Projects` from the home folder.
    pub fn at(path: &str) -> Option<Place> {
        let path = path.trim_end_matches('/');
        let path = path.strip_prefix("~/").unwrap_or(path);
        let all = [
            Place::Home,
            Place::Desktop,
            Place::Documents,
            Place::Downloads,
            Place::Pictures,
            Place::Music,
            Place::Projects,
            Place::Gallery,
        ];
        all.into_iter().find(|place| {
            let full = place.path();
            full == path || full.strip_prefix("~/") == Some(path)
        })
    }
}

impl Kind {
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Folder => lucide::FOLDER,
            Kind::Text => lucide::FILE_TEXT,
            Kind::Code => lucide::FILE_CODE,
            Kind::Image => lucide::FILE_IMAGE,
            Kind::Audio => lucide::MUSIC,
            Kind::Archive => lucide::FILE_ARCHIVE,
            Kind::Document => lucide::FILE,
            Kind::Disk => lucide::HARD_DRIVE,
        }
    }

    /// Selector-visible name, for the icon's colour.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Folder => "folder",
            Kind::Text => "text",
            Kind::Code => "code",
            Kind::Image => "image",
            Kind::Audio => "audio",
            Kind::Archive => "archive",
            Kind::Document => "document",
            Kind::Disk => "disk",
        }
    }
}

const HOME: &[Entry] = &[
    folder("Desktop", Some(Place::Desktop)),
    folder("Documents", Some(Place::Documents)),
    folder("Downloads", Some(Place::Downloads)),
    folder("Music", Some(Place::Music)),
    folder("Pictures", Some(Place::Pictures)),
    folder("Projects", Some(Place::Projects)),
    file("notes.md", Kind::Text),
    file("todo.txt", Kind::Text),
];

const DESKTOP: &[Entry] = &[folder("zgui-gallery", Some(Place::Gallery))];

const DOCUMENTS: &[Entry] = &[
    file("budget-2026.ods", Kind::Document),
    file("lease-agreement.pdf", Kind::Document),
    file("recipes.md", Kind::Text),
    file("talk-outline.md", Kind::Text),
    file("thesis-draft.odt", Kind::Document),
];

const DOWNLOADS: &[Entry] = &[
    file("invoice-0917.pdf", Kind::Document),
    file("wallpapers.zip", Kind::Archive),
    file("zgui-os-1.0.iso", Kind::Disk),
];

const PICTURES: &[Entry] = &[
    folder("Screenshots", None),
    file("aurora-tromso.jpg", Kind::Image),
    file("lofoten.jpg", Kind::Image),
    file("profile.png", Kind::Image),
];

const MUSIC: &[Entry] = &[
    file("northern-lines.flac", Kind::Audio),
    file("tidal.flac", Kind::Audio),
];

const PROJECTS: &[Entry] = &[
    folder("dotfiles", None),
    folder("zgui-gallery", Some(Place::Gallery)),
];

const GALLERY: &[Entry] = &[
    folder("assets", None),
    folder("crates", None),
    folder("src", None),
    file("Cargo.toml", Kind::Code),
    file("Cargo.lock", Kind::Code),
    file("README.md", Kind::Text),
    file("rustfmt.toml", Kind::Code),
];

const TRASH: &[Entry] = &[
    file("old-logo.svg", Kind::Image),
    file("draft-v1.md", Kind::Text),
];

/// What `cat` prints for a file, by the path it was asked for.
pub fn contents(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name {
        "notes.md" => Some(NOTES_MD),
        "todo.txt" => Some(TODO_TXT),
        "README.md" => Some(README_MD),
        "Cargo.toml" => Some(CARGO_TOML),
        "recipes.md" => Some(RECIPES_MD),
        _ => None,
    }
}

const NOTES_MD: &str = "# Notes\n\n- Order a replacement charger\n- Book the ferry to Bodø \
                        for the 24th\n- Call Jonas about the demo\n";
const TODO_TXT: &str = "[x] renew passport\n[ ] back up the laptop\n[ ] answer Mira's email\n";
const README_MD: &str = "# zgui gallery\n\nThe living reference for zgui and zgui-ui.\n\n    \
                         cargo run --release\n";
const CARGO_TOML: &str = "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n\n\
                          [workspace.package]\nversion = \"0.1.0\"\nedition = \"2024\"\n";
const RECIPES_MD: &str = "# Kanelbullar\n\n500 g flour, 75 g sugar, 2 tsp cardamom,\n\
                          25 g yeast, 250 ml milk, 100 g butter.\n";
